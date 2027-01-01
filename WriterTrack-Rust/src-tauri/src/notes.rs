use chrono::Local;
use rusqlite::{params, Connection};
use serde::Serialize;
use std::{fs, path::PathBuf, process::Command};
use tauri::State;

pub struct NotesData { pub db_path: PathBuf }

#[derive(Clone, Serialize)]
#[serde(rename_all="camelCase")]
pub struct NoteFolder { pub id:i64, pub name:String, pub is_system:bool }
#[derive(Clone, Serialize)]
#[serde(rename_all="camelCase")]
pub struct NoteItem { pub id:i64, pub title:String, pub path:Option<String>, pub content:Option<String>, pub genre_tag:Option<String>, pub folder_id:Option<i64>, pub folder_name:Option<String>, pub added_at:String, pub needs_tag:bool }

fn db(state:&NotesData)->Result<Connection,String>{
 let c=Connection::open(&state.db_path).map_err(|e|e.to_string())?;
 c.execute_batch("PRAGMA foreign_keys=ON;
 CREATE TABLE IF NOT EXISTS note_folders(id INTEGER PRIMARY KEY,name TEXT NOT NULL COLLATE NOCASE UNIQUE,is_system INTEGER NOT NULL DEFAULT 0,created_at TEXT NOT NULL);
 CREATE TABLE IF NOT EXISTS notes(id INTEGER PRIMARY KEY,title TEXT NOT NULL,path TEXT,content TEXT,genre_tag TEXT,folder_id INTEGER REFERENCES note_folders(id) ON DELETE SET NULL,added_at TEXT NOT NULL);").map_err(|e|e.to_string())?;
 Ok(c)
}
fn folder_id(c:&Connection,name:&str,is_system:bool)->Result<i64,String>{
 c.execute("INSERT OR IGNORE INTO note_folders(name,is_system,created_at) VALUES(?1,?2,?3)",params![name,if is_system{1}else{0},Local::now().to_rfc3339()]).map_err(|e|e.to_string())?;
 c.query_row("SELECT id FROM note_folders WHERE name=?1",[name],|r|r.get(0)).map_err(|e|e.to_string())
}
fn classify(title:&str,body:&str)->Option<String>{
 let text=format!("{} {}",title,body).to_lowercase();
 let genres:[(&str,&[&str]);10]=[
 ("Dark Fantasy",&["dark fantasy","fantasia sombria","trevas","maldição","maldito","demônio","demonio","necrom","sombrio","ritual","bruxa","bruxaria","sangue","apocalipse","monstro"]),
 ("Fantasia",&["fantasia","dragão","dragao","elfo","magia","reino","feiticeiro","feitiço","feitiço","espada","castelo"]),
 ("Terror",&["terror","horror","assombração","assombracao","fantasma","medo","entidade","possessão","possessao","pesadelo"]),
 ("Ficção científica",&["ficção científica","ficcao cientifica","sci-fi","espaço","espaco","robô","robo","alienígena","alienigena","planeta","tecnologia","futuro"]),
 ("Mistério",&["mistério","misterio","investigação","investigacao","detetive","crime","pista","suspeito","enigma"]),
 ("Romance",&["romance","paixão","paixao","amor","casal","namoro","coração","coracao"]),
 ("Aventura",&["aventura","viagem","expedição","expedicao","exploração","exploracao","jornada","tesouro"]),
 ("Drama",&["drama","família","familia","luto","conflito","amizade","memória","memoria"]),
 ("Histórico",&["histórico","historico","século","seculo","guerra","império","imperio","medieval"," década","década"]),
 ("RPG / Worldbuilding",&["rpg","personagem","ficha","campanha","sistema","habilidade","lore","worldbuilding","facção","faccao"])
 ];
 let mut best:Option<(&str,usize)>=None;
 for (genre,words) in genres { let score=words.iter().filter(|w|text.contains(**w)).count(); if score>best.map(|x|x.1).unwrap_or(0){best=Some((genre,score));}}
 best.filter(|x|x.1>=2).map(|x|x.0.to_string())
}
fn extract(path:&std::path::Path)->String{
 let ext=path.extension().and_then(|x|x.to_str()).unwrap_or("").to_ascii_lowercase();
 if let Ok(meta)=fs::metadata(path){if meta.len()>50*1024*1024{return String::new()}}
 if ext=="pdf"{if let Ok(bytes)=fs::read(path){return pdf_extract::extract_text_from_mem(&bytes).unwrap_or_default()}}
 if ["docx","odt","epub"].contains(&ext.as_str()){
  if let Ok(bytes)=fs::read(path){
   if let Ok(mut archive)=zip::ZipArchive::new(std::io::Cursor::new(bytes)){
    let wanted=if ext=="docx"{"word/document.xml"}else if ext=="odt"{"content.xml"}else{""};
    let mut out=String::new();
    for i in 0..archive.len(){if let Ok(mut file)=archive.by_index(i){
     let name=file.name().to_ascii_lowercase();
     if (ext!="epub"&&name==wanted)||(ext=="epub"&&(name.ends_with(".xhtml")||name.ends_with(".html"))){
      if file.size()>16*1024*1024{continue}let mut raw=String::new();
      if std::io::Read::read_to_string(&mut file,&mut raw).is_ok(){let mut in_tag=false;for ch in raw.chars(){match ch{'<'=>{in_tag=true;out.push(' ')},'>'=>in_tag=false,_ if !in_tag=>out.push(ch),_=>{}}}out.push('\n')}
     }
    }}
    if !out.trim().is_empty(){return out}
   }
  }
 }
 if ["txt","md","markdown","csv","rst","tex","html","htm","rtf"].contains(&ext.as_str()){
  if let Ok(bytes)=fs::read(path){let raw=String::from_utf8_lossy(&bytes).to_string();if ext=="html"||ext=="htm"{let mut out=String::new();let mut inside=false;for ch in raw.chars(){match ch{'<'=>inside=true,'>'=>inside=false,_ if !inside=>out.push(ch),_=>{}}}return out}return raw}
 }
 String::new()
}
fn item(c:&Connection,id:i64)->Result<NoteItem,String>{
 c.query_row("SELECT n.id,n.title,n.path,n.content,n.genre_tag,n.folder_id,f.name,n.added_at FROM notes n LEFT JOIN note_folders f ON f.id=n.folder_id WHERE n.id=?1",[id],|r|{
  let tag:Option<String>=r.get(4)?; let folder:Option<i64>=r.get(5)?;
  Ok(NoteItem{id:r.get(0)?,title:r.get(1)?,path:r.get(2)?,content:r.get(3)?,genre_tag:tag.clone(),folder_id:folder,folder_name:r.get(6)?,added_at:r.get(7)?,needs_tag:tag.is_none()})
 }).map_err(|e|e.to_string())
}
#[tauri::command]
pub fn list_note_folders(state:State<'_,NotesData>)->Result<Vec<NoteFolder>,String>{
 let c=db(&state)?; let mut s=c.prepare("SELECT id,name,is_system FROM note_folders ORDER BY is_system DESC,name COLLATE NOCASE").map_err(|e|e.to_string())?;
 let rows=s.query_map([],|r|Ok(NoteFolder{id:r.get(0)?,name:r.get(1)?,is_system:r.get::<_,i64>(2)?!=0})).map_err(|e|e.to_string())?;
 rows.map(|r|r.map_err(|e|e.to_string())).collect()
}
#[tauri::command]
pub fn list_notes(state:State<'_,NotesData>)->Result<Vec<NoteItem>,String>{
 let c=db(&state)?; let mut s=c.prepare("SELECT id FROM notes ORDER BY added_at DESC,id DESC").map_err(|e|e.to_string())?;
 let ids=s.query_map([],|r|r.get::<_,i64>(0)).map_err(|e|e.to_string())?;
 let mut out=Vec::new();for id in ids{out.push(item(&c,id.map_err(|e|e.to_string())?)?)}Ok(out)
}
#[tauri::command]
pub fn create_note_folder(name:String,state:State<'_,NotesData>)->Result<i64,String>{
 let name=name.trim();if name.is_empty()||name.len()>60{return Err("O nome da pasta deve ter entre 1 e 60 caracteres.".into())}
 let c=db(&state)?;folder_id(&c,name,false)
}
#[tauri::command]
pub fn delete_note_folder(id:i64,state:State<'_,NotesData>)->Result<(),String>{
 if id<=0{return Err("Pasta inválida.".into())}let c=db(&state)?;
 let system:i64=c.query_row("SELECT is_system FROM note_folders WHERE id=?1",[id],|r|r.get(0)).map_err(|e|e.to_string())?;
 if system!=0{return Err("Pastas automáticas não podem ser excluídas. Você pode excluir ou renomear os documentos.".into())}
 c.execute("DELETE FROM note_folders WHERE id=?1",[id]).map_err(|e|e.to_string())?;Ok(())
}
#[tauri::command]
pub fn create_note(title:String,content:String,tag:Option<String>,state:State<'_,NotesData>)->Result<NoteItem,String>{
 let title=title.trim();if title.is_empty()||title.len()>160{return Err("O título deve ter entre 1 e 160 caracteres.".into())}
 if content.len()>2_000_000{return Err("A anotação excede o limite de 2 MB.".into())}
 let c=db(&state)?;let clean=tag.map(|x|x.trim().to_string()).filter(|x|!x.is_empty());
 let fid=if let Some(t)=clean.as_ref(){Some(folder_id(&c,t,false)?)}else{None};
 c.execute("INSERT INTO notes(title,content,genre_tag,folder_id,added_at) VALUES(?1,?2,?3,?4,?5)",params![title,content,clean,fid,Local::now().to_rfc3339()]).map_err(|e|e.to_string())?;
 item(&c,c.last_insert_rowid())
}
#[tauri::command]
pub fn update_note(id:i64,title:String,content:String,tag:Option<String>,state:State<'_,NotesData>)->Result<NoteItem,String>{
 let title=title.trim();if id<=0||title.is_empty()||title.len()>160{return Err("O título deve ter entre 1 e 160 caracteres.".into())}
 if content.len()>2_000_000{return Err("A anotação excede o limite de 2 MB.".into())}
 let clean=tag.map(|x|x.trim().to_string()).filter(|x|!x.is_empty());
 let c=db(&state)?;let fid=if let Some(t)=clean.as_ref(){Some(folder_id(&c,t,false)?)}else{None};
 let n=c.execute("UPDATE notes SET title=?1,content=?2,genre_tag=?3,folder_id=?4 WHERE id=?5",params![title,content,clean,fid,id]).map_err(|e|e.to_string())?;
 if n==0{return Err("Anotação não encontrada.".into())}item(&c,id)
}
#[tauri::command]
pub fn import_note_files(state:State<'_,NotesData>)->Result<Vec<NoteItem>,String>{
 let Some(paths)=rfd::FileDialog::new().set_title("Adicionar arquivos à central de anotações").pick_files() else{return Ok(Vec::new())};
 let c=db(&state)?;let mut out=Vec::new();
 for path in paths {
  if !path.is_file(){continue}
  let title=path.file_stem().and_then(|x|x.to_str()).unwrap_or("Arquivo sem título").to_string();
  let body=extract(&path);let tag=classify(&title,&body);
  let fid=if let Some(t)=tag.as_ref(){Some(folder_id(&c,t,true)?)}else{None};
  c.execute("INSERT INTO notes(title,path,genre_tag,folder_id,added_at) VALUES(?1,?2,?3,?4,?5)",params![title,path.to_string_lossy(),tag,fid,Local::now().to_rfc3339()]).map_err(|e|e.to_string())?;
  out.push(item(&c,c.last_insert_rowid())?);
 }
 Ok(out)
}
#[tauri::command]
pub fn set_note_tag(id:i64,tag:String,state:State<'_,NotesData>)->Result<NoteItem,String>{
 let tag=tag.trim();if id<=0||tag.is_empty()||tag.len()>60{return Err("Informe uma tag válida.".into())}
 let c=db(&state)?;let fid=folder_id(&c,tag,false)?;
 let n=c.execute("UPDATE notes SET genre_tag=?1,folder_id=?2 WHERE id=?3",params![tag,fid,id]).map_err(|e|e.to_string())?;
 if n==0{return Err("Documento não encontrado.".into())}item(&c,id)
}
#[tauri::command]
pub fn delete_note(id:i64,state:State<'_,NotesData>)->Result<(),String>{
 if id<=0{return Err("Documento inválido.".into())}let c=db(&state)?;c.execute("DELETE FROM notes WHERE id=?1",[id]).map_err(|e|e.to_string())?;Ok(())
}
#[tauri::command]
pub fn open_note_file(id:i64,state:State<'_,NotesData>)->Result<(),String>{
 if id<=0{return Err("Documento inválido.".into())}let c=db(&state)?;
 let path:Option<String>=c.query_row("SELECT path FROM notes WHERE id=?1",[id],|r|r.get(0)).map_err(|e|e.to_string())?;
 let path=path.ok_or("Esta anotação não possui arquivo externo.")?;let p=PathBuf::from(path);
 if !p.is_file(){return Err("O arquivo original não está mais nesse local.".into())}
 #[cfg(target_os="windows")] {Command::new("explorer.exe").arg(&p).spawn().map_err(|e|e.to_string())?;}
 #[cfg(not(target_os="windows"))] {let _=&p;return Err("A abertura direta está disponível nesta versão para Windows.".into());}
 Ok(())
}
