use chrono::Local;
use rusqlite::{params, Connection};
use serde::Serialize;
use std::{path::PathBuf, process::Command};
use tauri::{AppHandle, Manager, State};

pub struct ProjectData { pub db_path: PathBuf }

#[derive(Serialize)]
pub struct ProjectFile { id:i64, name:String, path:String, extension:String, size_bytes:u64, added_at:String }
#[derive(Serialize)]
pub struct Project { id:i64, title:String, category:String, status:String, description:String, created_at:String, updated_at:String, files:Vec<ProjectFile> }
#[derive(Serialize)]
pub struct WritingSession { id:i64, project_id:Option<i64>, project_title:String, started_at:String, duration_seconds:u64, words_written:u64, pages_written:u64 }

fn db(state:&ProjectData)->Result<Connection,String>{
 let c=Connection::open(&state.db_path).map_err(|e|e.to_string())?;
 c.execute_batch("PRAGMA foreign_keys=ON;
 CREATE TABLE IF NOT EXISTS projects(id INTEGER PRIMARY KEY,title TEXT NOT NULL,category TEXT NOT NULL,status TEXT NOT NULL DEFAULT 'active',description TEXT NOT NULL DEFAULT '',created_at TEXT NOT NULL,updated_at TEXT NOT NULL);
 CREATE TABLE IF NOT EXISTS project_files(id INTEGER PRIMARY KEY,project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,name TEXT NOT NULL,path TEXT NOT NULL,extension TEXT NOT NULL,size_bytes INTEGER NOT NULL DEFAULT 0,added_at TEXT NOT NULL,UNIQUE(project_id,path));
 CREATE TABLE IF NOT EXISTS writing_sessions(id INTEGER PRIMARY KEY,project_id INTEGER REFERENCES projects(id) ON DELETE SET NULL,started_at TEXT NOT NULL,duration_seconds INTEGER NOT NULL,words_written INTEGER NOT NULL DEFAULT 0,pages_written INTEGER NOT NULL DEFAULT 0);").map_err(|e|e.to_string())?;
 let count:i64=c.query_row("SELECT COUNT(*) FROM projects",[],|r|r.get(0)).map_err(|e|e.to_string())?;
 if count==0 {
  let now=Local::now().to_rfc3339();
  let seeds=[
   ("O Bairro do Limoeiro Azul","Livro","active","Romance semificcional sobre Alexandre, Laje Bela e as amizades da infância e adolescência."),
   ("Penumbra RPG","RPG / universo","active","Sistema de RPG investigativo e universo sobrenatural, com bestiário, alquimia, Umbra e suas facções."),
   ("Luar Sangrento","Campanha de RPG","active","Uma história Penumbra RPG ambientada em Topo de Laje, Ceará, em 1922."),
   ("Ordem dos Cangaceiros","Universo / roteiro","active","Projeto sobrenatural inspirado no sertão nordestino, cangaço, botijas e caçadores."),
   ("Slimon Capture","Jogo Roblox","active","Jogo de coleta de criaturas Slimons, ferramentas de captura, biomas e progressão."),
   ("MoveFIT","Marca / projeto digital","paused","Identidade visual, mascote e materiais digitais da MoveFIT."),
   ("As 3 Incursões","Projeto de jogo / registro","completed","Crônicas das missões do grupo em Astroneer: Desolo, Calidor e Glacio.")
  ];
  for (title,category,status,description) in seeds { c.execute("INSERT INTO projects(title,category,status,description,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?5)",params![title,category,status,description,now]).map_err(|e|e.to_string())?; }
 }
 Ok(c)
}
fn files_for(c:&Connection,pid:i64)->Result<Vec<ProjectFile>,String>{
 let mut s=c.prepare("SELECT id,name,path,extension,size_bytes,added_at FROM project_files WHERE project_id=?1 ORDER BY added_at DESC").map_err(|e|e.to_string())?;
 let rows=s.query_map([pid],|r|Ok(ProjectFile{id:r.get(0)?,name:r.get(1)?,path:r.get(2)?,extension:r.get(3)?,size_bytes:r.get::<_,i64>(4)?.max(0) as u64,added_at:r.get(5)?})).map_err(|e|e.to_string())?;
 rows.map(|x|x.map_err(|e|e.to_string())).collect()
}
#[tauri::command]
pub fn list_projects(state:State<'_,ProjectData>)->Result<Vec<Project>,String>{
 let c=db(&state)?; let mut s=c.prepare("SELECT id,title,category,status,description,created_at,updated_at FROM projects ORDER BY updated_at DESC,id DESC").map_err(|e|e.to_string())?;
 let rows=s.query_map([],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?,r.get::<_,String>(4)?,r.get::<_,String>(5)?,r.get::<_,String>(6)?))).map_err(|e|e.to_string())?;
 let mut out=Vec::new(); for row in rows {let (id,title,category,status,description,created_at,updated_at)=row.map_err(|e|e.to_string())?;out.push(Project{id,title,category,status,description,created_at,updated_at,files:files_for(&c,id)?});} Ok(out)
}
#[tauri::command]
pub fn create_project(title:String,category:String,description:String,state:State<'_,ProjectData>)->Result<i64,String>{
 let title=title.trim(); if title.is_empty()||title.len()>120{return Err("O título deve ter entre 1 e 120 caracteres.".into())}
 let category=category.trim(); if category.is_empty()||category.len()>60{return Err("Informe uma categoria válida.".into())}
 if description.len()>4000{return Err("A descrição é muito longa.".into())}
 let c=db(&state)?; let now=Local::now().to_rfc3339();
 c.execute("INSERT INTO projects(title,category,status,description,created_at,updated_at) VALUES(?1,?2,'active',?3,?4,?4)",params![title,category,description,now]).map_err(|e|e.to_string())?;
 Ok(c.last_insert_rowid())
}
#[tauri::command]
pub fn update_project(id:i64,title:String,category:String,status:String,description:String,state:State<'_,ProjectData>)->Result<(),String>{
 if id<=0||title.trim().is_empty()||title.len()>120||category.trim().is_empty()||description.len()>4000{return Err("Dados do projeto inválidos.".into())}
 if !["active","paused","completed","archived"].contains(&status.as_str()){return Err("Status inválido.".into())}
 let c=db(&state)?; let n=c.execute("UPDATE projects SET title=?1,category=?2,status=?3,description=?4,updated_at=?5 WHERE id=?6",params![title.trim(),category.trim(),status,description,Local::now().to_rfc3339(),id]).map_err(|e|e.to_string())?;
 if n==0{return Err("Projeto não encontrado.".into())} Ok(())
}
#[tauri::command]
pub fn delete_project(id:i64,state:State<'_,ProjectData>)->Result<(),String>{
 if id<=0{return Err("Projeto inválido.".into())} let c=db(&state)?; c.execute("DELETE FROM projects WHERE id=?1",[id]).map_err(|e|e.to_string())?; Ok(())
}
#[tauri::command]
pub fn attach_project_file(app:AppHandle,project_id:i64,state:State<'_,ProjectData>)->Result<Option<String>,String>{
 if project_id<=0{return Err("Projeto inválido.".into())}
 let c=db(&state)?; let exists:i64=c.query_row("SELECT COUNT(*) FROM projects WHERE id=?1",[project_id],|r|r.get(0)).map_err(|e|e.to_string())?;
 if exists==0{return Err("Projeto não encontrado.".into())}
 let Some(path)=app.dialog().file().blocking_pick_file().map_err(|e|e.to_string())? else{return Ok(None)};
 let path=path.into_path().map_err(|e|e.to_string())?;
 let meta=std::fs::metadata(&path).map_err(|e|e.to_string())?;
 let name=path.file_name().and_then(|s|s.to_str()).unwrap_or("Arquivo").to_string();
 let ext=path.extension().and_then(|s|s.to_str()).unwrap_or("").to_ascii_lowercase();
 c.execute("INSERT OR IGNORE INTO project_files(project_id,name,path,extension,size_bytes,added_at) VALUES(?1,?2,?3,?4,?5,?6)",params![project_id,name,path.to_string_lossy(),ext,meta.len().min(i64::MAX as u64) as i64,Local::now().to_rfc3339()]).map_err(|e|e.to_string())?;
 c.execute("UPDATE projects SET updated_at=?1 WHERE id=?2",params![Local::now().to_rfc3339(),project_id]).map_err(|e|e.to_string())?;
 Ok(Some(name))
}
#[tauri::command]
pub fn remove_project_file(file_id:i64,state:State<'_,ProjectData>)->Result<(),String>{
 if file_id<=0{return Err("Arquivo inválido.".into())} let c=db(&state)?; c.execute("DELETE FROM project_files WHERE id=?1",[file_id]).map_err(|e|e.to_string())?; Ok(())
}
#[tauri::command]
pub fn open_project_file(file_id:i64,state:State<'_,ProjectData>)->Result<(),String>{
 if file_id<=0{return Err("Arquivo inválido.".into())} let c=db(&state)?;
 let path:String=c.query_row("SELECT path FROM project_files WHERE id=?1",[file_id],|r|r.get(0)).map_err(|e|e.to_string())?;
 let p=PathBuf::from(path); if !p.is_file(){return Err("O arquivo original não está mais nesse local.".into())}
 #[cfg(target_os="windows")] { Command::new("explorer.exe").arg(&p).spawn().map_err(|e|e.to_string())?; }
 #[cfg(not(target_os="windows"))] { let _=&p; return Err("A abertura direta está disponível nesta versão para Windows.".into()); }
 Ok(())
}
#[tauri::command]
pub fn save_session(project_id:Option<i64>,started_at:String,duration_seconds:u64,words_written:u64,pages_written:u64,state:State<'_,ProjectData>)->Result<(),String>{
 if duration_seconds==0||duration_seconds>86400{return Err("Duração de sessão inválida.".into())}
 let c=db(&state)?;
 if let Some(pid)=project_id {let n:i64=c.query_row("SELECT COUNT(*) FROM projects WHERE id=?1",[pid],|r|r.get(0)).map_err(|e|e.to_string())?;if n==0{return Err("Projeto não encontrado.".into())}}
 c.execute("INSERT INTO writing_sessions(project_id,started_at,duration_seconds,words_written,pages_written) VALUES(?1,?2,?3,?4,?5)",params![project_id,started_at,duration_seconds.min(i64::MAX as u64) as i64,words_written.min(i64::MAX as u64) as i64,pages_written.min(i64::MAX as u64) as i64]).map_err(|e|e.to_string())?; Ok(())
}
#[tauri::command]
pub fn list_sessions(state:State<'_,ProjectData>)->Result<Vec<WritingSession>,String>{
 let c=db(&state)?; let mut s=c.prepare("SELECT ws.id,ws.project_id,COALESCE(p.title,'Projeto removido'),ws.started_at,ws.duration_seconds,ws.words_written,ws.pages_written FROM writing_sessions ws LEFT JOIN projects p ON p.id=ws.project_id ORDER BY ws.id DESC LIMIT 300").map_err(|e|e.to_string())?;
 let rows=s.query_map([],|r|Ok(WritingSession{id:r.get(0)?,project_id:r.get(1)?,project_title:r.get(2)?,started_at:r.get(3)?,duration_seconds:r.get::<_,i64>(4)?.max(0) as u64,words_written:r.get::<_,i64>(5)?.max(0) as u64,pages_written:r.get::<_,i64>(6)?.max(0) as u64})).map_err(|e|e.to_string())?;
 rows.map(|r|r.map_err(|e|e.to_string())).collect()
}
