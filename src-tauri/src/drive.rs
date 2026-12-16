use base64::{engine::general_purpose::URL_SAFE_NO_PAD,Engine};
use rand::{rngs::OsRng,RngCore};
use sha2::{Sha256,Digest};
use serde_json::{json,Value};
use std::time::{Duration,Instant};
use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;
use tokio::{net::TcpListener,io::{AsyncReadExt,AsyncWriteExt}};
use url::Url;
use zeroize::Zeroizing;
fn random()->String{let mut b=[0u8;32];OsRng.fill_bytes(&mut b);URL_SAFE_NO_PAD.encode(b)}
pub struct Session{access_token:Zeroizing<String>,refresh_token:Option<Zeroizing<String>>,id:String,secret:Zeroizing<String>,expires:Instant}
impl Session{pub async fn access(&mut self)->Result<Zeroizing<String>,String>{if Instant::now()<self.expires{return Ok(self.access_token.clone());}let refresh=self.refresh_token.as_ref().ok_or_else(||"Google session expired; reconnect.".to_string())?;let response=client()?.post("https://oauth2.googleapis.com/token").form(&[("client_id",self.id.as_str()),("client_secret",self.secret.as_str()),("refresh_token",refresh.as_str()),("grant_type","refresh_token")]).send().await.map_err(|_|"Google token refresh failed; reconnect if needed.".to_string())?;if !response.status().is_success(){return Err("Google session expired or revoked; reconnect.".into());}let v:Value=response.json().await.map_err(|_|"Invalid Google token response".to_string())?;self.access_token=Zeroizing::new(v["access_token"].as_str().ok_or_else(||"Missing access token".to_string())?.to_string());self.expires=expiry(&v);if let Some(r)=v["refresh_token"].as_str(){self.refresh_token=Some(Zeroizing::new(r.to_string()));}Ok(self.access_token.clone())}}
fn expiry(v:&Value)->Instant{Instant::now()+Duration::from_secs(v["expires_in"].as_u64().unwrap_or(3600).min(86400).saturating_sub(60))}
fn client()->Result<reqwest::Client,String>{reqwest::Client::builder().timeout(Duration::from_secs(300)).redirect(reqwest::redirect::Policy::none()).build().map_err(|_|"Cannot initialize HTTPS client".into())}
pub async fn authorize(app:AppHandle,id:String,secret:Zeroizing<String>)->Result<Session,String>{
 let listener=TcpListener::bind("127.0.0.1:0").await.map_err(|_|"Cannot open local OAuth callback".to_string())?;
 let port=listener.local_addr().map_err(|_|"Cannot read local callback".to_string())?.port();
 let redirect=format!("http://127.0.0.1:{port}/oauth2callback");
 let state=random();let verifier=Zeroizing::new(random());let challenge=URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
 let mut url=Url::parse("https://accounts.google.com/o/oauth2/v2/auth").unwrap();
 url.query_pairs_mut().extend_pairs([("client_id",id.as_str()),("redirect_uri",redirect.as_str()),("response_type","code"),("scope","https://www.googleapis.com/auth/drive.file"),("state",state.as_str()),("code_challenge",challenge.as_str()),("code_challenge_method","S256"),("access_type","offline"),("prompt","consent select_account")]);
 app.opener().open_url(url.as_str(),None::<&str>).map_err(|_|"Could not open browser".to_string())?;
 let callback=tokio::time::timeout(Duration::from_secs(180),async {
  loop {
   let (mut stream,_)=listener.accept().await.map_err(|_|"OAuth callback failed".to_string())?;
   let mut buffer=vec![0u8;8192];let mut used=0;
   while used<buffer.len(){let n=match tokio::time::timeout(Duration::from_secs(3),stream.read(&mut buffer[used..])).await{Ok(Ok(n))=>n,_=>0};if n==0{break;}used+=n;if buffer[..used].windows(4).any(|s|s==b"\r\n\r\n"){break;}}
   let request=String::from_utf8_lossy(&buffer[..used]);let line=request.lines().next().unwrap_or("");let mut p=line.split_whitespace();
   let method=p.next().unwrap_or("");let path=p.next().unwrap_or("");
   let parsed=Url::parse(&format!("http://127.0.0.1{path}")).ok();
   if method!="GET"||!parsed.as_ref().is_some_and(|u|u.path()=="/oauth2callback"){let _=stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await;continue;}
   let pairs:std::collections::HashMap<String,String>=parsed.unwrap().query_pairs().into_owned().collect();
   if pairs.get("state")!=Some(&state){let _=stream.write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await;continue;}
   let body="Return to DadoNotes. You may close this tab.";
   let response=format!("HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",body.len(),body);
   let _=stream.write_all(response.as_bytes()).await;
   break pairs.get("code").cloned().ok_or_else(||"Google authorization declined".to_string());
  }
 }).await.map_err(|_|"Google authorization timed out".to_string())??;
 let code=Zeroizing::new(callback);
 let response=client()?.post("https://oauth2.googleapis.com/token").form(&[("client_id",id.as_str()),("client_secret",secret.as_str()),("code",code.as_str()),("code_verifier",verifier.as_str()),("redirect_uri",redirect.as_str()),("grant_type","authorization_code")]).send().await.map_err(|_|"Google token exchange failed".to_string())?;
 if !response.status().is_success(){return Err(format!("Google authorization failed ({})",response.status()));}
 let v:Value=response.json().await.map_err(|_|"Invalid Google token response".to_string())?;
 let access_token=Zeroizing::new(v["access_token"].as_str().ok_or_else(||"Missing access token".to_string())?.to_owned());let refresh_token=v["refresh_token"].as_str().map(|s|Zeroizing::new(s.to_owned()));Ok(Session{access_token,refresh_token,id,secret,expires:expiry(&v)})
}
pub async fn upload(token:&str,encrypted:String)->Result<(),String>{
 let metadata=json!({"name":"DadoNotes-backup.dadonotes","mimeType":"application/octet-stream","appProperties":{"dadonotes":"backup-v1"}});
 let c=client()?;let size=encrypted.len();
 let init=c.post("https://www.googleapis.com/upload/drive/v3/files?uploadType=resumable").bearer_auth(token).header("X-Upload-Content-Type","application/octet-stream").header("X-Upload-Content-Length",size.to_string()).json(&metadata).send().await.map_err(|_|"Google Drive upload session failed".to_string())?;
 if !init.status().is_success(){return Err(format!("Google Drive upload session failed ({}); reconnect if expired.",init.status()));}
 let location=init.headers().get(reqwest::header::LOCATION).and_then(|v|v.to_str().ok()).ok_or("Google Drive did not return an upload URL")?;
 let url=Url::parse(location).map_err(|_|"Invalid upload session URL")?;
 if url.scheme()!="https"||!matches!(url.host_str(),Some("www.googleapis.com"|"upload.googleapis.com"))||url.port_or_known_default()!=Some(443)||!url.username().is_empty()||url.password().is_some(){return Err("Unexpected Google upload host".into());}
 let res=c.put(url).bearer_auth(token).header("Content-Type","application/octet-stream").header("Content-Length",size.to_string()).header("Content-Range",format!("bytes 0-{}/{size}",size-1)).body(encrypted).send().await.map_err(|_|"Google Drive upload failed".to_string())?;
 if !res.status().is_success(){return Err(format!("Google Drive upload failed ({}); retry manually.",res.status()));}Ok(())
}
pub async fn download(token:&str)->Result<String,String>{
 let c=client()?;
 let res=c.get("https://www.googleapis.com/drive/v3/files").bearer_auth(token).query(&[("q","trashed = false and appProperties has { key='dadonotes' and value='backup-v1' }"),("orderBy","createdTime desc"),("pageSize","1"),("fields","files(id,size)")]).send().await.map_err(|_|"Google Drive list failed".to_string())?;
 if !res.status().is_success(){return Err(format!("Google Drive list failed ({}); reconnect if expired.",res.status()));}
 let v:Value=res.json().await.map_err(|_|"Invalid Drive list response".to_string())?;
 let f=v["files"].as_array().and_then(|a|a.first()).ok_or_else(||"No DadoNotes backups found".to_string())?;
 let id=f["id"].as_str().ok_or_else(||"Invalid Drive file".to_string())?;
 if !id.chars().all(|c|c.is_ascii_alphanumeric()||c=='-'||c=='_'){return Err("Invalid Drive file identifier".into());}
 if f["size"].as_str().and_then(|s|s.parse::<u64>().ok()).unwrap_or(u64::MAX)>crate::storage::MAX_ENVELOPE as u64{return Err("Backup too large".into());}
 let mut res=c.get(format!("https://www.googleapis.com/drive/v3/files/{id}?alt=media")).bearer_auth(token).send().await.map_err(|_|"Google Drive download failed".to_string())?;
 if !res.status().is_success(){return Err(format!("Google Drive download failed ({})",res.status()));}
 let mut data=Vec::new();while let Some(chunk)=res.chunk().await.map_err(|_|"Download interrupted".to_string())?{if data.len()+chunk.len()>crate::storage::MAX_ENVELOPE{return Err("Backup too large".into());}data.extend_from_slice(&chunk);}
 String::from_utf8(data).map_err(|_|"Invalid backup".into())
}
