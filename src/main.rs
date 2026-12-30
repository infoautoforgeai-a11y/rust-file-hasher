use sha2::{Digest,Sha256};use std::{env,fs,io::{self,Read},process};
fn hash<R:Read>(mut r:R)->io::Result<String>{let mut h=Sha256::new();let mut buf=[0u8;65536];loop{let n=r.read(&mut buf)?;if n==0{break}h.update(&buf[..n]);}Ok(format!("{:x}",h.finalize()))}
fn main(){let a:Vec<String>=env::args().skip(1).collect();if a.is_empty(){eprintln!("usage: file-hasher <file> [file ...]");process::exit(2)}let mut bad=false;for p in a{match fs::File::open(&p).and_then(hash){Ok(d)=>println!("{d}  {p}"),Err(e)=>{eprintln!("{p}: {e}");bad=true}}}if bad{process::exit(1)}}
#[cfg(test)]mod tests{use super::*;#[test]fn known_sha256(){assert_eq!(hash(&b"abc"[..]).unwrap(),"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");}}
