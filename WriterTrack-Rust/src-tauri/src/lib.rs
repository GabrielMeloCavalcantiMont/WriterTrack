use chrono::Local;
use notify::{Config, Event, RecommendedWatcher, RecursiveMode, Watcher};
use rusqlite::{params, Connection};
use serde::Serialize;
use serde_json::Value;
use std::{fs, io::Cursor, path::{Path, PathBuf}, sync::{Arc, Mutex}, time::Duration};
use tauri::{Emitter, Manager, State};
use tauri_plugin_updater::UpdaterExt;
use zip::ZipArchive;
mod projects;
mod notes;
mod editor;

#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct UpdateInfo { version: String, notes: String, date: Option<String> }

#[derive(Clone, Serialize)]
#[serde(rename_all="camelCase")]
struct DayStat { day: String, words: u64, pages: u64 }
#[derive(Clone, Serialize)]
#[serde(rename_all="camelCase")]
struct Snapshot {
    path: String, pages: u64, words: u64, sentences: u64, characters: u64,
    format: String, supported: bool, message: String, timestamp: String, document_text: String,
    delta_words: u64, delta_pages: u64, history: Vec<DayStat>,
}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct AppStateView {
    daily_goal: u64, file_path: Option<String>, snapshot: Option<Snapshot>, history: Vec<DayStat>,
}
struct Inner {
    db_path: PathBuf, file_path: Option<PathBuf>, last_snapshot: Option<Snapshot>,
    watcher: Option<RecommendedWatcher>, daily_goal: u64,
}
struct AppData { inner: Arc<Mutex<Inner>> }

fn db_connect(path: &Path) -> Result<Connection, String> {
    let conn = Connection::open(path).map_err(|e| e.to_string())?;
    conn.execute_batch("PRAGMA foreign_keys=ON; PRAGMA busy_timeout=3000;").map_err(|e|e.to_string())?;
    conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;
      CREATE TABLE IF NOT EXISTS settings(key TEXT PRIMARY KEY,value TEXT NOT NULL);
      CREATE TABLE IF NOT EXISTS daily_stats(day TEXT PRIMARY KEY,words INTEGER NOT NULL DEFAULT 0,pages INTEGER NOT NULL DEFAULT 0);")
      .map_err(|e| e.to_string())?;
    Ok(conn)
}
fn read_goal(c: &Connection) -> u64 {
    c.query_row("SELECT value FROM settings WHERE key='daily_goal'", [], |r| r.get::<_,String>(0))
     .ok().and_then(|s| s.parse().ok()).unwrap_or(2)
}
fn save_setting(c: &Connection, key: &str, value: &str) -> Result<(),String> {
    c.execute("INSERT INTO settings(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",params![key,value])
     .map_err(|e|e.to_string())?; Ok(())
}
fn read_file_path(c: &Connection) -> Option<PathBuf> {
    c.query_row("SELECT value FROM settings WHERE key='file_path'",[],|r|r.get::<_,String>(0))
     .ok().map(PathBuf::from).filter(|p|p.exists())
}
fn history(c: &Connection) -> Result<Vec<DayStat>,String> {
    let mut st=c.prepare("SELECT day,words,pages FROM daily_stats ORDER BY day DESC").map_err(|e|e.to_string())?;
    let rows=st.query_map([],|r|Ok(DayStat{day:r.get(0)?,words:r.get::<_,i64>(1)? as u64,pages:r.get::<_,i64>(2)? as u64})).map_err(|e|e.to_string())?;
    rows.map(|r|r.map_err(|e|e.to_string())).collect()
}
fn add_daily(c:&Connection, words:u64, pages:u64)->Result<(),String>{
    if words==0 && pages==0{return Ok(())}
    let day=Local::now().format("%Y-%m-%d").to_string();
    c.execute("INSERT INTO daily_stats(day,words,pages) VALUES(?1,?2,?3) ON CONFLICT(day) DO UPDATE SET words=words+excluded.words,pages=pages+excluded.pages",
      params![day,words as i64,pages as i64]).map_err(|e|e.to_string())?; Ok(())
}
fn count_text(s:&str)->(u64,u64,u64){
    let words=s.split_whitespace().filter(|w|w.chars().any(char::is_alphanumeric)).count() as u64;
    let sentences=s.chars().filter(|c|matches!(c,'.'|'!'|'?'|'…')).count() as u64;
    (words,sentences,s.chars().count() as u64)
}

// WriterSolo stores WDZ projects as ZIP files containing script.json. Text is
// represented by timestamped insert/delete operations in each branch's data/*/.c records.
fn utf16_to_byte(s:&str, units:usize)->usize {
    if units==0{return 0}
    let mut used=0usize;
    for (idx,ch) in s.char_indices() {
        let n=ch.len_utf16();
        if used+n>units{return idx}
        used+=n;
        if used==units{return idx+ch.len_utf8()}
    }
    s.len()
}
fn apply_insert(s:&mut String, pos:usize, value:&str) {
    let idx=utf16_to_byte(s,pos.min(s.encode_utf16().count()));
    s.insert_str(idx,value);
}
fn apply_delete(s:&mut String, pos:usize, count:usize) {
    let total=s.encode_utf16().count();
    let start_units=pos.min(total);
    let end_units=start_units.saturating_add(count).min(total);
    let start=utf16_to_byte(s,start_units);
    let end=utf16_to_byte(s,end_units);
    if start<=end { s.replace_range(start..end,""); }
}
fn parse_wdz(bytes:&[u8])->Result<(u64,String),String>{
    let mut archive=ZipArchive::new(Cursor::new(bytes)).map_err(|e|format!("WDZ inválido ou não reconhecido: {e}"))?;
    let mut file=archive.by_name("script.json").map_err(|_|"O WDZ não contém script.json.".to_string())?;
    if file.size()>64*1024*1024{return Err("O conteúdo interno do WDZ excede o limite seguro de 64 MB.".into())}
    let mut raw=String::new();
    std::io::Read::read_to_string(&mut file,&mut raw).map_err(|e|format!("Não foi possível ler script.json: {e}"))?;
    let root:Value=serde_json::from_str(&raw).map_err(|e|format!("script.json inválido: {e}"))?;
    let branch_id=root.pointer("/extras/active_branch_id").and_then(Value::as_str).unwrap_or("-");
    let branch=root.pointer(&format!("/b/{}",branch_id.replace('~',"~0").replace('/',"~1")))
        .or_else(||root.pointer("/b/-")).ok_or("Não foi possível localizar o ramo principal do projeto WDZ.")?;
    let pages=branch.pointer("/details/stats/num_pages").and_then(Value::as_u64).unwrap_or(0);
    let nodes=branch.get("h").and_then(Value::as_object).ok_or("Estrutura de dados do WDZ não reconhecida.")?;
    let mut by_line:std::collections::BTreeMap<String,Vec<(i64,Value)>>=std::collections::BTreeMap::new();
    for node in nodes.values(){
        let Some(path)=node.get("l").and_then(Value::as_str) else{continue};
        if !path.starts_with("data/") || !path.contains("/.c/"){continue}
        let Some(line_id)=path.strip_prefix("data/").and_then(|s|s.split('/').next()) else{continue};
        let Some(encoded)=node.get("v").and_then(Value::as_str) else{continue};
        let Ok(event)=serde_json::from_str::<Value>(encoded) else{continue};
        let ts=event.get(2).and_then(Value::as_i64).or_else(||node.get("t").and_then(Value::as_i64)).unwrap_or(0);
        by_line.entry(line_id.to_string()).or_default().push((ts,event));
    }
    let mut text=String::new();
    for (_line,mut events) in by_line {
        events.sort_by_key(|(ts,_)|*ts);
        let mut line=String::new();
        for (_ts,event) in events {
            let Some(ops)=event.get(1).and_then(Value::as_array) else{continue};
            for op in ops {
                let Some(pair)=op.as_array() else{continue};
                if pair.len()<2{continue}
                let Some(kind)=pair[0].as_str() else{continue};
                let Some(args)=pair[1].as_array() else{continue};
                if args.len()<4{continue}
                let pos=args[2].as_u64().unwrap_or(0) as usize;
                match kind {
                    "i" => if let Some(value)=args[3].as_str(){apply_insert(&mut line,pos,value)},
                    "d" => {let count=args[3].as_u64().or_else(||args[3].as_i64().map(|n|n.max(0) as u64)).unwrap_or(0) as usize;apply_delete(&mut line,pos,count)},
                    _ => {}
                }
            }
        }
        if !line.trim().is_empty(){text.push_str(&line);text.push('\n');}
    }
    if text.trim().is_empty(){return Err("O WDZ foi aberto, mas não foi possível reconstruir o texto do ramo principal.".into())}
    Ok((pages,text))
}

fn xml_text(raw:&str)->String{
 let mut out=String::new();let mut in_tag=false;
 for ch in raw.chars(){match ch{'<'=>in_tag=true,'>'=>{in_tag=false;out.push(' ')},_ if !in_tag=>out.push(ch),_=>{}}}
 out.replace("&amp;","&").replace("&lt;","<").replace("&gt;",">").replace("&quot;","\"").replace("&apos;","'")
}
fn html_text(raw:&str)->String{
 let mut out=String::new();let mut in_tag=false;
 for ch in raw.chars(){match ch{'<'=>{in_tag=true;out.push(' ')},'>'=>in_tag=false,_ if !in_tag=>out.push(ch),_=>{}}}
 xml_text(&out)
}
fn rtf_text(raw:&str)->String{
 let mut out=String::new();let mut chars=raw.chars().peekable();let mut depth=0usize;
 while let Some(ch)=chars.next(){match ch{
  '{'=>depth+=1,'}'=>depth=depth.saturating_sub(1),
  '\\'=>{if let Some(n)=chars.next(){match n{
   '\\'|'{'|'}'=>if depth>0{out.push(n)},
   '\''=>{let a=chars.next().unwrap_or('0');let b=chars.next().unwrap_or('0');if let Ok(v)=u8::from_str_radix(&format!("{}{}",a,b),16){out.push(v as char)}},
   c if c.is_ascii_alphabetic()=>{let mut word=String::new();word.push(c);while let Some(p)=chars.peek(){if p.is_ascii_alphabetic(){word.push(chars.next().unwrap())}else{break}}
    if chars.peek()==Some(&'-'){chars.next();}
    let mut num=String::new();while let Some(p)=chars.peek(){if p.is_ascii_digit(){num.push(chars.next().unwrap())}else{break}}
    if chars.peek()==Some(&' '){chars.next();}
    if word=="par"||word=="line"{out.push('\n')}else if word=="tab"{out.push('\t')}else if word=="u"{if let Ok(v)=num.parse::<i32>(){out.push(char::from_u32(v.rem_euclid(65536) as u32).unwrap_or('�'));}if chars.peek()==Some(&'?'){chars.next();}}
   },_=>{}
  }}},
  _ if depth>0=>out.push(ch),_=>{}
 }}
 out
}
fn archive_xml_text(bytes:&[u8],name:&str)->Result<String,String>{
 let mut archive=ZipArchive::new(Cursor::new(bytes)).map_err(|e|format!("Arquivo compactado inválido: {e}"))?;
 let mut file=archive.by_name(name).map_err(|_|format!("O arquivo não contém {name}."))?;
 if file.size()>64*1024*1024{return Err("O texto interno excede o limite seguro de 64 MB.".into())}
 let mut raw=String::new();std::io::Read::read_to_string(&mut file,&mut raw).map_err(|e|e.to_string())?;
 Ok(xml_text(&raw))
}
fn extract_epub(bytes:&[u8])->Result<String,String>{
 let mut archive=ZipArchive::new(Cursor::new(bytes)).map_err(|e|format!("EPUB inválido: {e}"))?;
 let mut names=Vec::new();for i in 0..archive.len(){let f=archive.by_index(i).map_err(|e|e.to_string())?;let n=f.name().to_ascii_lowercase();if n.ends_with(".xhtml")||n.ends_with(".html")||n.ends_with(".htm"){names.push(f.name().to_string())}}
 names.sort();let mut out=String::new();
 for name in names{let mut f=archive.by_name(&name).map_err(|e|e.to_string())?;if f.size()>16*1024*1024{continue}let mut raw=String::new();if std::io::Read::read_to_string(&mut f,&mut raw).is_ok(){out.push_str(&html_text(&raw));out.push('\n')}}
 if out.trim().is_empty(){Err("Não foi possível extrair texto do EPUB.".into())}else{Ok(out)}
}
fn read_text_format(path:&Path,ext:&str)->Result<String,String>{
 let meta=fs::metadata(path).map_err(|e|e.to_string())?;if meta.len()>128*1024*1024{return Err("O documento excede o limite de leitura de 128 MB.".into())}
 let bytes=fs::read(path).map_err(|e|e.to_string())?;
 if ext=="docx"||ext=="odt"{return archive_xml_text(&bytes,if ext=="docx"{"word/document.xml"}else{"content.xml"})}
 if ext=="epub"{return extract_epub(&bytes)}
 let raw=String::from_utf8_lossy(&bytes);
 Ok(match ext{"rtf"=>rtf_text(&raw),"html"|"htm"=>html_text(&raw),_=>raw.to_string()})
}
fn estimate_pages(words:u64)->u64{if words==0{0}else{(words+299)/300}}

fn scan(path:&Path)->Result<(u64,u64,u64,u64,String,bool,String,String),String>{
    let ext=path.extension().and_then(|x|x.to_str()).unwrap_or("").to_ascii_lowercase();
    if ext=="pdf" {
        let meta=fs::metadata(path).map_err(|e|e.to_string())?;
        if meta.len()>128*1024*1024{return Err("O PDF excede o limite de leitura de 128 MB.".into())}
        let bytes=fs::read(path).map_err(|e|e.to_string())?;
        let text=pdf_extract::extract_text_from_mem(&bytes).map_err(|e|format!("Não foi possível ler o PDF: {e}"))?;
        let (words,sentences,chars)=count_text(&text);
        // Parse the PDF page tree; raw-byte marker counting misses compressed objects.
        let pages=lopdf::Document::load_mem(&bytes)
            .map_err(|e|format!("Não foi possível contar as páginas do PDF: {e}"))?
            .get_pages().len() as u64;
        Ok((pages,words,sentences,chars,"PDF".into(),true,String::new(),text))
    } else if ext=="wdz" {
        let meta=fs::metadata(path).map_err(|e|e.to_string())?;
        if meta.len()>128*1024*1024{return Err("O WDZ excede o limite de leitura de 128 MB.".into())}
        let bytes=fs::read(path).map_err(|e|format!("Não foi possível abrir o WDZ: {e}"))?;
        let (pages,text)=parse_wdz(&bytes)?;
        let (words,sentences,chars)=count_text(&text);
        Ok((pages,words,sentences,chars,"WDZ · WriterSolo".into(),true,String::new(),text))
    } else if ["txt","md","markdown","rst","tex","csv","rtf","docx","odt","html","htm","epub"].contains(&ext.as_str()) {
        let text=read_text_format(path,&ext)?;
        let (words,sentences,chars)=count_text(&text);
        let label=match ext.as_str(){"txt"=>"Texto simples","md"|"markdown"=>"Markdown","rst"=>"reStructuredText","tex"=>"LaTeX","csv"=>"CSV","rtf"=>"RTF","docx"=>"Word DOCX","odt"=>"OpenDocument ODT","html"|"htm"=>"HTML","epub"=>"EPUB",_=>"Texto"};
        let pages=estimate_pages(words);
        Ok((pages,words,sentences,chars,format!("{} · páginas estimadas",label),true,String::new(),text))
    } else { Err("Formato não suportado. Compatíveis: PDF, WDZ, DOCX, ODT, RTF, TXT, MD, HTML, EPUB, CSV, RST e TEX.".into()) }
}
fn make_snapshot(path:&Path, prev:Option<&Snapshot>, c:&Connection)->Result<Snapshot,String>{
    let (pages,words,sentences,characters,format,supported,message,document_text)=scan(path)?;
    let same=prev.map(|p|p.path==path.to_string_lossy() && p.supported && supported).unwrap_or(false);
    let delta_words=if same {words.saturating_sub(prev.unwrap().words)} else {0};
    let delta_pages=if same {pages.saturating_sub(prev.unwrap().pages)} else {0};
    add_daily(c,delta_words,delta_pages)?;
    Ok(Snapshot{path:path.to_string_lossy().to_string(),pages,words,sentences,characters,format,supported,message,
      timestamp:Local::now().to_rfc3339(),delta_words,delta_pages,history:history(c)?,document_text})
}
fn emit_error(app:&tauri::AppHandle,msg:String){let _=app.emit("app-error",msg);}
fn update_file(app:&tauri::AppHandle,state:&AppData){
    let result=(||->Result<Snapshot,String>{
        let mut inner=state.inner.lock().map_err(|e|e.to_string())?;
        let path=inner.file_path.clone().ok_or("Nenhum arquivo conectado")?;
        let c=db_connect(&inner.db_path)?;
        let snap=make_snapshot(&path,inner.last_snapshot.as_ref(),&c)?;
        inner.last_snapshot=Some(snap.clone()); Ok(snap)
    })();
    match result {Ok(s)=>{let _=app.emit("file-update",s);},Err(e)=>emit_error(app,e)}
}
fn start_watch(app:&tauri::AppHandle,state:&AppData,path:PathBuf)->Result<(),String>{
    let parent=path.parent().ok_or("Pasta do manuscrito não encontrada")?.to_path_buf();
    let target=path.canonicalize().unwrap_or(path.clone());
    let ah=app.clone(); let sh=state.inner.clone();
    let mut watcher=RecommendedWatcher::new(move |res:Result<Event,notify::Error>|{
        let Ok(event)=res else{return};
        // Editors may save by writing a temporary file and renaming it over
        // the original. Match the target path and its filename so atomic saves
        // are detected even when the event path cannot be canonicalized yet.
        let changed=event.paths.iter().any(|p|{
            p.canonicalize().unwrap_or_else(|_|p.clone())==target
                || p.file_name().is_some() && p.file_name()==target.file_name()
        });
        if changed {
            std::thread::sleep(Duration::from_millis(450));
            update_file(&ah,&AppData{inner:sh.clone()});
        }
    },Config::default()).map_err(|e|e.to_string())?;
    watcher.watch(&parent,RecursiveMode::NonRecursive).map_err(|e|e.to_string())?;
    state.inner.lock().map_err(|e|e.to_string())?.watcher=Some(watcher);
    Ok(())
}

#[tauri::command]
fn get_app_version(app: tauri::AppHandle) -> String {
    app.package_info().version.to_string()
}

#[tauri::command]
async fn check_for_update(app: tauri::AppHandle) -> Result<Option<UpdateInfo>, String> {
    let public_key = option_env!("WRITERTRACK_UPDATER_PUBLIC_KEY").unwrap_or("");
    if public_key.trim().is_empty() {
        return Err("O atualizador ainda aguarda a configuração da chave pública de assinatura.".into());
    }
    let updater = app.updater_builder().pubkey(public_key).build().map_err(|e| e.to_string())?;
    let update = updater.check().await.map_err(|e| e.to_string())?;
    Ok(update.map(|u| UpdateInfo { version: u.version, notes: u.body.unwrap_or_default(), date: u.date.map(|d| d.to_string()) }))
}

#[tauri::command]
async fn install_update(app: tauri::AppHandle) -> Result<(), String> {
    let public_key = option_env!("WRITERTRACK_UPDATER_PUBLIC_KEY").unwrap_or("");
    if public_key.trim().is_empty() {
        return Err("O atualizador ainda aguarda a configuração da chave pública de assinatura.".into());
    }
    let updater = app.updater_builder().pubkey(public_key).build().map_err(|e| e.to_string())?;
    let update = updater.check().await.map_err(|e| e.to_string())?.ok_or("Não há atualização disponível.")?;
    update.download_and_install(|_, _| {}, || {}).await.map_err(|e| e.to_string())?;
    app.restart();
}

#[tauri::command]
fn get_state(state:State<'_,AppData>)->Result<AppStateView,String>{
    let inner=state.inner.lock().map_err(|e|e.to_string())?;
    let c=db_connect(&inner.db_path)?;
    Ok(AppStateView{daily_goal:inner.daily_goal,file_path:inner.file_path.as_ref().map(|p|p.to_string_lossy().to_string()),
      snapshot:inner.last_snapshot.clone(),history:history(&c)?})
}
#[tauri::command]
fn choose_file(app:tauri::AppHandle,state:State<'_,AppData>)->Result<Option<String>,String>{
    let picked=rfd::FileDialog::new().add_filter("Manuscritos e textos",&["pdf","wdz","docx","odt","rtf","txt","md","markdown","rst","tex","csv","html","htm","epub"]).pick_file();
    let Some(path)=picked else{return Ok(None)};
    {
        let mut inner=state.inner.lock().map_err(|e|e.to_string())?;
        inner.watcher.take(); inner.file_path=Some(path.clone()); inner.last_snapshot=None;
        let c=db_connect(&inner.db_path)?; save_setting(&c,"file_path",&path.to_string_lossy())?;
    }
    start_watch(&app,&state,path.clone())?; update_file(&app,&state);
    Ok(Some(path.to_string_lossy().to_string()))
}
#[tauri::command]
fn set_active_project_file(app:tauri::AppHandle,file_id:i64,state:State<'_,AppData>,projects:State<'_,projects::ProjectData>)->Result<String,String>{
    if file_id<=0{return Err("Arquivo inválido.".into())}
    let c=Connection::open(&projects.db_path).map_err(|e|e.to_string())?;
    let path:String=c.query_row("SELECT path FROM project_files WHERE id=?1",[file_id],|r|r.get(0)).map_err(|e|e.to_string())?;
    let path=PathBuf::from(path);
    let ext=path.extension().and_then(|x|x.to_str()).unwrap_or("").to_ascii_lowercase();
    if !["pdf","wdz","docx","odt","rtf","txt","md","markdown","rst","tex","csv","html","htm","epub"].contains(&ext.as_str()){return Err("Formato não suportado para acompanhamento.".into())}
    if !path.is_file(){return Err("O arquivo original não está mais nesse local.".into())}
    {
      let mut inner=state.inner.lock().map_err(|e|e.to_string())?;
      inner.watcher.take(); inner.file_path=Some(path.clone()); inner.last_snapshot=None;
      let db=db_connect(&inner.db_path)?; save_setting(&db,"file_path",&path.to_string_lossy())?;
    }
    start_watch(&app,&state,path.clone())?;
    update_file(&app,&state);
    Ok(path.to_string_lossy().to_string())
}
#[tauri::command]
fn set_goal(goal:u64,state:State<'_,AppData>)->Result<u64,String>{
    let goal=goal.clamp(1,100); let mut inner=state.inner.lock().map_err(|e|e.to_string())?;
    let c=db_connect(&inner.db_path)?; save_setting(&c,"daily_goal",&goal.to_string())?;
    inner.daily_goal=goal; Ok(goal)
}
#[tauri::command]
fn refresh(app:tauri::AppHandle,state:State<'_,AppData>)->Result<Option<Snapshot>,String>{
    update_file(&app,&state);
    Ok(state.inner.lock().map_err(|e|e.to_string())?.last_snapshot.clone())
}
pub fn run(){
    tauri::Builder::default()
      .plugin(tauri_plugin_updater::Builder::new().build())
      .setup(|app|{
        let db_path=app.path().app_data_dir()?.join("writertrack.sqlite3");
        if let Some(parent)=db_path.parent(){fs::create_dir_all(parent)?;}
        let c=db_connect(&db_path).map_err(std::io::Error::other)?;
        let goal=read_goal(&c); let restored=read_file_path(&c);
        app.manage(AppData{inner:Arc::new(Mutex::new(Inner{db_path:db_path.clone(),file_path:restored.clone(),last_snapshot:None,watcher:None,daily_goal:goal}))});
        app.manage(projects::ProjectData{db_path:db_path.clone()});
        app.manage(notes::NotesData{db_path:db_path.clone()});
        app.manage(editor::EditorData{db_path});
        if let Some(path)=restored {
            let handle=app.handle().clone(); let state=app.state::<AppData>();
            start_watch(&handle,&state,path)?; update_file(&handle,&state);
        }
        Ok(())
      })
      .invoke_handler(tauri::generate_handler![get_state,choose_file,set_goal,refresh,set_active_project_file,get_app_version,check_for_update,install_update,projects::list_projects,projects::create_project,projects::update_project,projects::delete_project,projects::attach_project_file,projects::remove_project_file,projects::open_project_file,projects::save_session,projects::list_sessions,notes::list_note_folders,notes::list_notes,notes::create_note_folder,notes::delete_note_folder,notes::create_note,notes::update_note,notes::import_note_files,notes::set_note_tag,notes::delete_note,notes::open_note_file,editor::list_documents,editor::load_document,editor::save_document])
      .on_window_event(|window,event|{
        if let tauri::WindowEvent::CloseRequested{api,..}=event {
            api.prevent_close();
            let app=window.app_handle().clone();
            if let Some(state)=app.try_state::<AppData>() {
                if let Ok(mut inner)=state.inner.lock(){inner.watcher.take();}
            }
            app.exit(0);
        }
      })
      .run(tauri::generate_context!())
      .expect("erro ao executar WriterTrack");
}
