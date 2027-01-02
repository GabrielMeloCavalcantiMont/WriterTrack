use chrono::Local;
use rusqlite::{params,Connection};
use serde::Serialize;
use tauri::State;
use std::path::PathBuf;

pub struct EditorData { pub db_path: PathBuf }
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct EditorDocument { id:i64,title:String,mode:String,content:String,updated_at:String }
fn db(s:&EditorData)->Result<Connection,String>{
 let c=Connection::open(&s.db_path).map_err(|e|e.to_string())?;
 c.execute_batch("CREATE TABLE IF NOT EXISTS editor_documents(id INTEGER PRIMARY KEY,title TEXT NOT NULL,mode TEXT NOT NULL CHECK(mode IN ('manuscript','screenplay')),content TEXT NOT NULL,updated_at TEXT NOT NULL);").map_err(|e|e.to_string())?; Ok(c)
}
#[tauri::command]
pub fn list_documents(state:State<'_,EditorData>)->Result<Vec<EditorDocument>,String>{
 let c=db(&state)?;let mut q=c.prepare("SELECT id,title,mode,content,updated_at FROM editor_documents ORDER BY updated_at DESC").map_err(|e|e.to_string())?;
 let rows=q.query_map([],|r|Ok(EditorDocument{id:r.get(0)?,title:r.get(1)?,mode:r.get(2)?,content:r.get(3)?,updated_at:r.get(4)?})).map_err(|e|e.to_string())?;
 rows.map(|x|x.map_err(|e|e.to_string())).collect()
}
#[tauri::command]
pub fn load_document(id:i64,state:State<'_,EditorData>)->Result<EditorDocument,String>{
 if id<=0{return Err("Documento inválido.".into())}let c=db(&state)?;
 c.query_row("SELECT id,title,mode,content,updated_at FROM editor_documents WHERE id=?1",[id],|r|Ok(EditorDocument{id:r.get(0)?,title:r.get(1)?,mode:r.get(2)?,content:r.get(3)?,updated_at:r.get(4)?})).map_err(|e|e.to_string())
}
#[tauri::command]
pub fn save_document(id:Option<i64>,title:String,mode:String,content:String,state:State<'_,EditorData>)->Result<EditorDocument,String>{
 let title=title.trim();if title.is_empty()||title.len()>160{return Err("O título deve ter entre 1 e 160 caracteres.".into())}
 if !["manuscript","screenplay"].contains(&mode.as_str()){return Err("Modo de documento inválido.".into())}
 if content.len()>20*1024*1024{return Err("O documento excede o limite de 20 MB.".into())}
 let c=db(&state)?;let now=Local::now().to_rfc3339();let doc_id=if let Some(i)=id{if i<=0{return Err("Documento inválido.".into())}let n=c.execute("UPDATE editor_documents SET title=?1,mode=?2,content=?3,updated_at=?4 WHERE id=?5",params![title,mode,content,now,i]).map_err(|e|e.to_string())?;if n==0{return Err("Documento não encontrado.".into())}i}else{c.execute("INSERT INTO editor_documents(title,mode,content,updated_at) VALUES(?1,?2,?3,?4)",params![title,mode,content,now]).map_err(|e|e.to_string())?;c.last_insert_rowid()};
 load_document(doc_id,state)
}
