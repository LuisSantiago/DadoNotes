use serde_json::{json,Value};
fn app_id()->Option<u32>{option_env!("DADO_FEEDBACK_APP_ID").and_then(|v|v.parse::<u32>().ok()).filter(|v|*v>0)}
#[tauri::command]pub fn feedback_available()->bool{app_id().is_some()}
fn payload(id:u32,kind:&str,title:&str,description:&str,email:&str,language:&str)->Result<Value,String>{
 if !matches!(kind,"bugs"|"feature_requests"|"contacts"){return Err("Unsupported feedback category".into());}
 if title.trim().is_empty()||title.chars().count()>180||description.trim().is_empty()||description.chars().count()>6000||email.len()>254{return Err("Invalid feedback fields".into());}
 if kind=="contacts"&&email.trim().is_empty(){return Err("Email required for contact".into());}
 if !email.is_empty()&&(!email.contains('@')||email.contains(char::is_whitespace)){return Err("Invalid email".into());}
 let body=format!("{}\n\n{}Language: {}",description.trim(),if email.trim().is_empty(){String::new()}else{format!("Reply email: {}\n",email.trim())},language.chars().take(16).collect::<String>());
 Ok(json!({"app_id":id,"title":title.trim(),"description":body,"app_version":env!("CARGO_PKG_VERSION"),"platform":format!("{} ({})",std::env::consts::OS,std::env::consts::ARCH)}))
}
#[tauri::command]pub async fn submit_feedback(kind:String,title:String,description:String,email:String,language:String)->Result<(),String>{
 let id=app_id().ok_or_else(||"Dado feedback application ID is not configured".to_string())?;
 let data=payload(id,&kind,&title,&description,&email,&language)?;
 let c=reqwest::Client::builder().timeout(std::time::Duration::from_secs(15)).redirect(reqwest::redirect::Policy::none()).build().map_err(|_|"Cannot initialize feedback transport".to_string())?;
 let res=c.post(format!("https://dadoapi.in.com.es/api/records/v1/{kind}")).json(&data).send().await.map_err(|_|"Could not reach feedback API".to_string())?;
 if !res.status().is_success(){return Err(format!("Feedback API returned HTTP {}. No automatic retry.",res.status().as_u16()));}Ok(())
}
#[cfg(test)]mod tests{use super::*;#[test]fn contract(){let v=payload(99,"bugs","Subject","Message","","en").unwrap();assert_eq!(v["app_id"],99);assert!(payload(99,"contacts","t","d","","en").is_err());assert!(payload(99,"other","t","d","","en").is_err());}}
