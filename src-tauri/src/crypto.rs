use aes_gcm::{aead::Aead, Aes256Gcm, KeyInit, Nonce};
use argon2::{Algorithm, Argon2, Params, Version};
use base64::{engine::general_purpose::STANDARD, Engine};
use rand::{rngs::OsRng, RngCore};
use serde::{Deserialize,Serialize};
use zeroize::Zeroizing;
const MAX: usize=crate::storage::MAX_WORKSPACE;
#[derive(Serialize,Deserialize)]
struct Envelope { format:String, version:u8, salt:String, nonce:String, ciphertext:String }
fn key(password:&str,salt:&[u8])->Result<Zeroizing<[u8;32]>,String>{
 if password.chars().count()<12 {return Err("Use a passphrase of at least 12 characters.".into());}
 let mut k=Zeroizing::new([0u8;32]);
 let params=Params::new(65536,3,1,Some(32)).map_err(|e|e.to_string())?;
 Argon2::new(Algorithm::Argon2id,Version::V0x13,params).hash_password_into(password.as_bytes(),salt,&mut *k).map_err(|e|e.to_string())?;
 Ok(k)
}
pub fn encrypt(data:&str,password:&str)->Result<String,String>{
 if data.len()>MAX{return Err("Workspace exceeds backup size limit.".into());}
 let mut salt=[0u8;16];let mut nonce=[0u8;12];OsRng.fill_bytes(&mut salt);OsRng.fill_bytes(&mut nonce);
 let k=key(password,&salt)?;
 let cipher=Aes256Gcm::new_from_slice(&*k).map_err(|_|"Invalid encryption key".to_string())?;
 let ct=cipher.encrypt(Nonce::from_slice(&nonce),data.as_bytes()).map_err(|_|"Encryption failed".to_string())?;
 serde_json::to_string(&Envelope{format:"DadoNotes-AES256GCM-Argon2id".into(),version:1,salt:STANDARD.encode(salt),nonce:STANDARD.encode(nonce),ciphertext:STANDARD.encode(ct)}).map_err(|e|e.to_string())
}
pub fn decrypt(input:&str,password:&str)->Result<String,String>{
 if input.len()>crate::storage::MAX_ENVELOPE{return Err("Backup too large".into());}
 let e:Envelope=serde_json::from_str(input).map_err(|_|"Invalid backup envelope".to_string())?;
 if e.version!=1||e.format!="DadoNotes-AES256GCM-Argon2id"{return Err("Unsupported backup version".into());}
 let dec=|s:&str|STANDARD.decode(s).map_err(|_|"Invalid backup encoding".to_string());
 let salt=dec(&e.salt)?;let nonce=dec(&e.nonce)?;let ct=dec(&e.ciphertext)?;
 if salt.len()!=16||nonce.len()!=12||ct.len()>MAX+16{return Err("Invalid backup fields".into());}
 let k=key(password,&salt)?;let c=Aes256Gcm::new_from_slice(&*k).map_err(|_|"Invalid key".to_string())?;
 let data=c.decrypt(Nonce::from_slice(&nonce),ct.as_ref()).map_err(|_|"Wrong passphrase or damaged backup".to_string())?;
 String::from_utf8(data).map_err(|_|"Invalid backup data".to_string())
}
#[cfg(test)]mod tests{use super::*;#[test]fn roundtrip_and_wrong_password(){let a=encrypt("secret note","a long test passphrase").unwrap();assert!(!a.contains("secret note"));assert_eq!(decrypt(&a,"a long test passphrase").unwrap(),"secret note");assert!(decrypt(&a,"wrong test passphrase").is_err());assert_ne!(a,encrypt("secret note","a long test passphrase").unwrap());}#[test]fn malformed(){assert!(decrypt("{}","a long test passphrase").is_err());}}
