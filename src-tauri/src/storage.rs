use base64::{engine::general_purpose::STANDARD,Engine};
use regex::Regex;
use rusqlite::{Connection,params,OptionalExtension};
use serde_json::Value;
use sha2::{Digest,Sha256};
use std::collections::{HashMap,HashSet};
use std::sync::LazyLock;
pub const MAX_WORKSPACE:usize=96*1024*1024;
pub const MAX_ENVELOPE:usize=140_000_000;
static DATA:LazyLock<Regex>=LazyLock::new(||Regex::new(r#"(?i)(<img\b[^>]*?\bsrc\s*=\s*["'])(data:image/(png|jpeg|webp|gif);base64,([A-Za-z0-9+/=]+))(["'])"#).unwrap());
static REF:LazyLock<Regex>=LazyLock::new(||Regex::new(r#"(?i)(<img\b[^>]*?\bsrc\s*=\s*["'])dadonotes-asset:([a-f0-9]{64})(["'])"#).unwrap());
fn hash(mime:&str,bytes:&[u8])->String{let mut h=Sha256::new();h.update(mime.as_bytes());h.update([0]);h.update(bytes);h.finalize().iter().map(|b|format!("{b:02x}")).collect::<Vec<_>>().join("")}
pub fn validate(data:&str)->Result<Value,String>{
 if data.len()>MAX_WORKSPACE{return Err("Workspace exceeds 96 MiB serialized. Export a backup and remove large images.".into());}
 let v:Value=serde_json::from_str(data).map_err(|_|"Invalid workspace".to_string())?;
 if !matches!(v["version"].as_u64(),Some(1|2|3))||!v["notes"].is_array()||(v["version"]!=1&&!v["folders"].is_array()){return Err("Invalid workspace version".into());}Ok(v)
}
pub fn init(c:&Connection)->Result<(),String>{c.execute_batch("PRAGMA journal_mode=WAL; CREATE TABLE IF NOT EXISTS workspace(id INTEGER PRIMARY KEY CHECK(id=1), data TEXT NOT NULL); CREATE TABLE IF NOT EXISTS attachments(id TEXT PRIMARY KEY, mime TEXT NOT NULL, content BLOB NOT NULL);").map_err(|e|e.to_string())}
pub fn save(c:&mut Connection,data:&str)->Result<(),String>{
 let mut v=validate(data)?;let mut assets:HashMap<String,(String,Vec<u8>)>=HashMap::new();let mut used=HashSet::new();
 for n in v["notes"].as_array_mut().ok_or("Invalid notes")?{
  if let Some(html)=n["html"].as_str(){
   if REF.is_match(html){return Err("Unexpected internal attachment reference".into());}
   let mut out=String::new();let mut last=0;
   for cap in DATA.captures_iter(html){let whole=cap.get(0).ok_or("Invalid image")?;let mime=cap[3].to_ascii_lowercase();let bytes=STANDARD.decode(&cap[4]).map_err(|_|"Invalid embedded image")?;if bytes.len()>2_000_000{return Err("Embedded image exceeds limit".into());}let id=hash(&mime,&bytes);used.insert(id.clone());assets.entry(id.clone()).or_insert((mime,bytes));out.push_str(&html[last..whole.start()]);out.push_str(&cap[1]);out.push_str("dadonotes-asset:");out.push_str(&id);out.push_str(&cap[5]);last=whole.end();}
   if last>0{out.push_str(&html[last..]);n["html"]=Value::String(out);}
  }
 }
 let tx=c.transaction().map_err(|e|e.to_string())?;
 for (id,(mime,bytes)) in assets{tx.execute("INSERT OR IGNORE INTO attachments(id,mime,content) VALUES(?1,?2,?3)",params![id,mime,bytes]).map_err(|e|e.to_string())?;}
 let stale={let mut stmt=tx.prepare("SELECT id FROM attachments").map_err(|e|e.to_string())?;let rows=stmt.query_map([],|r|r.get::<_,String>(0)).map_err(|e|e.to_string())?;let all=rows.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())?;all.into_iter().filter(|id|!used.contains(id)).collect::<Vec<_>>()};
 for id in stale{tx.execute("DELETE FROM attachments WHERE id=?1",params![id]).map_err(|e|e.to_string())?;}
 tx.execute("INSERT INTO workspace(id,data) VALUES(1,?1) ON CONFLICT(id) DO UPDATE SET data=excluded.data",params![serde_json::to_string(&v).map_err(|e|e.to_string())?]).map_err(|e|e.to_string())?;
 tx.commit().map_err(|e|e.to_string())
}
pub fn load(c:&Connection,empty:&str)->Result<String,String>{
 let stored:Option<String>=c.query_row("SELECT data FROM workspace WHERE id=1",[],|r|r.get(0)).optional().map_err(|e|e.to_string())?;
 let Some(raw)=stored else{return Ok(empty.into());};let mut v=validate(&raw)?;let mut cache:HashMap<String,String>=HashMap::new();
 for n in v["notes"].as_array_mut().ok_or("Invalid notes")?{
  if let Some(html)=n["html"].as_str(){let mut out=String::new();let mut last=0;for cap in REF.captures_iter(html){let whole=cap.get(0).ok_or("Invalid reference")?;let id=&cap[2];if !cache.contains_key(id){let (mime,bytes):(String,Vec<u8>)=c.query_row("SELECT mime,content FROM attachments WHERE id=?1",params![id],|r|Ok((r.get(0)?,r.get(1)?))).map_err(|_|"Missing image attachment; no data overwritten".to_string())?;if hash(&mime,&bytes)!=id||!matches!(mime.as_str(),"png"|"jpeg"|"webp"|"gif"){return Err("Image attachment integrity check failed".into());}cache.insert(id.to_string(),format!("data:image/{mime};base64,{}",STANDARD.encode(bytes)));}out.push_str(&html[last..whole.start()]);out.push_str(&cap[1]);out.push_str(&cache[id]);out.push_str(&cap[3]);last=whole.end();}
   if last>0{out.push_str(&html[last..]);n["html"]=Value::String(out);}
  }
 }
 let result=serde_json::to_string(&v).map_err(|e|e.to_string())?;validate(&result)?;Ok(result)
}
#[cfg(test)]mod tests{use super::*;#[test]fn images_are_deduplicated_and_restored(){let mut c=Connection::open_in_memory().unwrap();init(&c).unwrap();let html=r#"<p>hello</p><img src="data:image/png;base64,AAEC"/><img src="data:image/png;base64,AAEC"/>"#;let w=serde_json::json!({"version":3,"folders":[],"notes":[{"html":html}]});save(&mut c,&w.to_string()).unwrap();let count:i64=c.query_row("SELECT count(*) FROM attachments",[],|r|r.get(0)).unwrap();assert_eq!(count,1);let raw:String=c.query_row("SELECT data FROM workspace",[],|r|r.get(0)).unwrap();assert!(!raw.contains("base64"));let loaded:Value=serde_json::from_str(&load(&c,"{}").unwrap()).unwrap();assert_eq!(loaded,w);save(&mut c,r#"{"version":3,"folders":[],"notes":[]}"#).unwrap();assert_eq!(c.query_row("SELECT count(*) FROM attachments",[],|r|r.get::<_,i64>(0)).unwrap(),0);}
#[test]fn old_inline_data_is_readable(){let c=Connection::open_in_memory().unwrap();init(&c).unwrap();let raw=r#"{"version":2,"folders":[],"notes":[{"html":"<img src=\"data:image/png;base64,AAEC\">"}]}"#;c.execute("INSERT INTO workspace(id,data) VALUES(1,?1)",params![raw]).unwrap();assert_eq!(serde_json::from_str::<Value>(&load(&c,"{}").unwrap()).unwrap(),serde_json::from_str::<Value>(raw).unwrap());}}
