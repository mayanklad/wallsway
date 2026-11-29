use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand, ValueEnum};
use directories::ProjectDirs;
use rand::{Rng, seq::SliceRandom};
mod visual;
mod filenames;
mod scheduling;
use filenames::{wallpaper_id, history_ranks, canonical_name};
mod appearance;
use appearance::{scores, eligible};
use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf}, time::Duration};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, ValueEnum, PartialEq, Eq, Hash)]
#[serde(rename_all="lowercase")]
enum Mode { Normal, #[serde(alias="light-only")] Light, #[serde(alias="dark-only")] Dark, Balanced, System }
#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Config { history_limit: usize, search: String, appearance: Mode, query: String, categories: String, resolution: String, interval_minutes: u64, cache_mb: u64 }
impl Default for Config { fn default()->Self { Self { history_limit: 1000, search: String::new(), appearance: Mode::Normal, query: String::new(), categories: "111".into(), resolution: String::new(), interval_minutes: 30, cache_mb: 250 } } }
#[derive(Clone, Serialize, Deserialize)]
struct Wallpaper { id: String, path: String, thumbs: Thumbs }
#[derive(Clone, Serialize, Deserialize)]
struct Thumbs { small: String }
#[derive(Deserialize)]
struct Search { data: Vec<Wallpaper>, meta: SearchMeta }
#[derive(Deserialize)]
struct SearchMeta { last_page: u32 }
#[derive(Deserialize)]
struct SingleWallpaper { data: Wallpaper }
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct State { history_cursor: Option<usize>, score_version: u32, queued: Option<Queued>, queues: std::collections::HashMap<Mode,Queued>, history: Vec<String>, current: Option<String>, blacklist: Vec<String>, paused: bool, scores: std::collections::HashMap<String,(f64,f64)>, fingerprints: std::collections::HashMap<String, visual::Fingerprint> }
#[derive(Clone, Serialize, Deserialize)]
struct Queued { #[serde(default)] search: String, id: String, name: String, mode: Mode, query: String, categories: String, resolution: String }
#[derive(Parser)]
#[command(version, about="Appearance-aware wallpapers for KDE Plasma")]
struct Cli { #[command(subcommand)] command: Command }
#[derive(Subcommand)]
enum Command { Configure { #[arg(long)] history_limit: Option<usize>, #[arg(long, default_value="")] search: String, #[arg(long)] appearance: Mode, #[arg(long)] query: String, #[arg(long)] resolution: String, #[arg(long)] categories: String, #[arg(long)] interval_minutes: u64 }, Prefetch, Next, Previous, HistoryApply { index: usize, #[arg(long)] expected_name: Option<String> }, HistoryRemove { index: usize, #[arg(long)] expected_name: Option<String> }, HistoryClear, Pause, Resume, Status, Favorite, FavoriteAdd { name: String }, FavoriteRemove { name: String }, FavoriteApply { name: String }, Blacklist, Appearance { mode: Mode }, Daemon }
struct App { config: Config, state: State, root: PathBuf, cache: PathBuf, config_path: PathBuf, client: reqwest::blocking::Client }
fn atomic(path:&Path, bytes:&[u8])->Result<()> { use std::io::Write; let parent=path.parent().context("Missing parent directory")?; let mut tmp=tempfile::NamedTempFile::new_in(parent)?; tmp.write_all(bytes)?; tmp.as_file().sync_all()?; tmp.persist(path)?; Ok(()) }
const SCORE_VERSION: u32 = 6;
fn system_mode()->Mode {
 let result=(|| -> Result<u32> { let c=zbus::blocking::Connection::session()?; let p=zbus::blocking::Proxy::new(&c,"org.freedesktop.portal.Desktop","/org/freedesktop/portal/desktop","org.freedesktop.portal.Settings")?; let v:zbus::zvariant::OwnedValue=p.call("ReadOne", &("org.freedesktop.appearance","color-scheme"))?; Ok(u32::try_from(v)?) })();
 match result { Ok(1)=>Mode::Dark, Ok(2)=>Mode::Light, _=>Mode::Normal }
}
fn apply(path:&Path)->Result<()> {
 if !path.is_file(){bail!("Wallpaper file is missing") }
 let url=reqwest::Url::from_file_path(path).map_err(|_|anyhow::anyhow!("Invalid wallpaper path"))?;
 let script=format!("var ds=desktops(); for(var i=0;i<ds.length;i++){{var d=ds[i];d.wallpaperPlugin='org.kde.image';d.currentConfigGroup=['Wallpaper','org.kde.image','General'];d.writeConfig('Image',{});}}",serde_json::to_string(url.as_str())?);
 let c=zbus::blocking::Connection::session()?; let p=zbus::blocking::Proxy::new(&c,"org.kde.plasmashell","/PlasmaShell","org.kde.PlasmaShell")?; let _:String=p.call("evaluateScript", &(script,)).context("KDE wallpaper application failed")?; Ok(())
}
fn original_name(w:&Wallpaper)->Result<String> {
 let url=reqwest::Url::parse(&w.path)?;
 let name=url.path_segments().and_then(|mut x|x.next_back()).context("Missing image filename")?;
 if wallpaper_id(name)!=Some(w.id.as_str()) || canonical_name(name)?!=name {bail!("Unexpected image filename")}
 Ok(name.into())
}
impl App {
 fn open()->Result<Self> { let d=ProjectDirs::from("","","wallsway").context("No home directory")?; let root=d.data_dir().to_owned(); let cache=d.cache_dir().to_owned(); fs::create_dir_all(&root)?; fs::create_dir_all(&cache)?; fs::create_dir_all(d.config_dir())?; let favorites=root.join("favorites"); if favorites.is_dir(){for entry in fs::read_dir(&favorites)?{let entry=entry?;if !entry.file_type()?.is_file(){continue} let old=entry.file_name();let old=old.to_string_lossy();if let Ok(new)=canonical_name(&old){if new.as_str()!=old.as_ref() && !favorites.join(&new).exists(){fs::rename(entry.path(),favorites.join(new))?;}}}} let config_path=d.config_dir().join("config.toml"); if !config_path.exists(){atomic(&config_path,toml::to_string_pretty(&Config::default())?.as_bytes())?;} let config=toml::from_str(&fs::read_to_string(&config_path)?)?; let mut state:State=if root.join("state.json").exists(){serde_json::from_slice(&fs::read(root.join("state.json"))?)?}else{State::default()}; if state.score_version!=SCORE_VERSION {state.scores.clear();state.queues.clear();state.queued=None;state.score_version=SCORE_VERSION;} Ok(Self{config,state,root,cache,config_path,client:reqwest::blocking::Client::builder().timeout(Duration::from_secs(25)).redirect(reqwest::redirect::Policy::none()).user_agent(concat!("WallSway/", env!("CARGO_PKG_VERSION"))).build()?}) }
 fn add_favorite(&self,name:&str)->Result<()> {let target=canonical_name(name)?;let dir=self.root.join("favorites");fs::create_dir_all(&dir)?;atomic(&dir.join(target),&fs::read(self.cache.join(name))?)?;Ok(())}
 fn save(&self)->Result<()> {atomic(&self.root.join("state.json"),&serde_json::to_vec_pretty(&self.state)?)}
 fn reset_schedule(&self)->Result<()> { scheduling::bump(&self.root) }
 fn effective(&self)->Mode {if self.config.appearance==Mode::System {system_mode()}else{self.config.appearance}}
 fn fetch(&self,url:&str)->Result<Vec<u8>> { let u=reqwest::Url::parse(url)?; if u.scheme()!="https" || !matches!(u.host_str(),Some("w.wallhaven.cc"|"th.wallhaven.cc")){bail!("Unexpected image host")}; let mut response=self.client.get(u).send()?.error_for_status()?; let mut bytes=Vec::new(); use std::io::Read; response.by_ref().take(32*1024*1024+1).read_to_end(&mut bytes)?; if bytes.len()>32*1024*1024 {bail!("Image too large")}; Ok(bytes) }
 fn prune_cache(&mut self)->Result<()> {
 let mut queues=std::mem::take(&mut self.state.queues); queues.retain(|mode,q|self.queue_valid(q,*mode) && (self.config.appearance==Mode::System || *mode==self.config.appearance)); self.state.queues=queues;
 let mut files=Vec::new(); let mut total=0u64;
 for entry in fs::read_dir(&self.cache)? {let e=entry?; let m=e.metadata()?; if !e.file_type()?.is_file(){continue} let name=e.file_name().to_string_lossy().into_owned(); if !matches!(e.path().extension().and_then(|x|x.to_str()),Some("jpg"|"jpeg"|"png"|"webp")){continue} total=total.saturating_add(m.len()); files.push((m.modified().ok(),name,m.len()));}
 files.sort_by_key(|x|x.0); let limit=self.config.cache_mb.saturating_mul(1024*1024);
 for (_,name,size) in files {if total<=limit{break} if self.state.current.as_ref()==Some(&name) || self.state.queued.as_ref().is_some_and(|q|q.name==name) || self.state.queues.values().any(|q|q.name==name){continue} fs::remove_file(self.cache.join(&name))?; total=total.saturating_sub(size);}
 self.save()
 }
 fn queue_valid(&self, q:&Queued, mode:Mode)->bool {
 (mode==Mode::Normal || self.state.scores.get(&q.id).is_some_and(|&pair|eligible(mode,pair))) && q.search==self.config.search && q.mode==mode && q.query==self.config.query && q.categories==self.config.categories && q.resolution==self.config.resolution && !self.state.blacklist.contains(&q.id) && self.state.current.as_deref().and_then(wallpaper_id)!=Some(q.id.as_str()) && self.cache.join(&q.name).is_file()
 }
 fn next(&mut self)->Result<()> {
 let mode=self.effective();
 self.prepare(mode)?;
 let q=self.state.queues.get(&mode).cloned().context("No prefetched wallpaper")?;
 if !self.queue_valid(&q,self.effective()) { bail!("Appearance changed during download; retry") }
 apply(&self.cache.join(&q.name))?;
 self.state.queues.clear(); self.state.history.push(q.name.clone()); self.state.history_cursor=None; self.trim_history(); self.state.current=Some(q.name); self.save()?; self.reset_schedule()?; self.prune_cache()?; println!("https://wallhaven.cc/w/{}",q.id); Ok(())
 }
 fn trim_history(&mut self) { let limit=self.config.history_limit; if limit>0 && self.state.history.len()>limit {let excess=self.state.history.len()-limit;self.state.history.drain(..excess);self.state.history_cursor=self.state.history_cursor.map(|i|i.saturating_sub(excess));} }
 fn restore(&mut self,name:&str)->Result<()> {if Path::new(name).file_name().and_then(|x|x.to_str())!=Some(name){bail!("Invalid history filename")};let path=self.cache.join(name);if !path.is_file(){let id=wallpaper_id(name).context("Invalid wallpaper ID")?;if id.is_empty()||!id.chars().all(|c|c.is_ascii_alphanumeric()){bail!("Invalid wallpaper ID")};let favorite=self.root.join("favorites").join(canonical_name(name)?); if favorite.is_file(){atomic(&path,&fs::read(favorite)?)?;}else{let w:SingleWallpaper=self.client.get(format!("https://wallhaven.cc/api/v1/w/{id}")).send()?.error_for_status()?.json()?;let bytes=self.fetch(&w.data.path)?;atomic(&path,&bytes)?;}}apply(&path)?;self.state.queues.clear();self.state.queued=None;self.state.current=Some(name.into());Ok(())}
 fn prefetch(&mut self)->Result<()> {
 let mode=self.effective(); self.prepare(mode) }
 fn verify_candidate(&mut self,w:&Wallpaper,mode:Mode)->Option<(Vec<u8>,image::ImageFormat)> {
 let bytes=self.fetch(&w.path).ok()?;let format=image::guess_format(&bytes).ok()?;
 if !matches!(format,image::ImageFormat::Jpeg|image::ImageFormat::Png|image::ImageFormat::WebP){return None}
 let (width,height)=image::ImageReader::with_format(std::io::Cursor::new(&bytes),format).into_dimensions().ok()?;
 if width==0 || height==0 || u64::from(width)*u64::from(height)>80_000_000{return None}
 if mode==Mode::Normal {image::load_from_memory_with_format(&bytes,format).ok()?;} else {let pair=scores(&bytes).ok()?;self.state.scores.insert(w.id.clone(),pair);if !eligible(mode,pair){return None}}
 Some((bytes,format))
 }
 fn prepare(&mut self, mode:Mode)->Result<()> {
 if let Some(q)=self.state.queued.take(){self.state.queues.entry(q.mode).or_insert(q);}
 if self.state.queues.get(&mode).is_some_and(|q|self.queue_valid(q,mode)){return Ok(())} self.state.queues.remove(&mode); self.save()?;
  let mut rng=rand::thread_rng(); let seed:String=(0..6).map(|_| (b'a'+rng.gen_range(0..26)) as char).collect();
 let mut params: Vec<(String,String)> = vec![("q".into(),self.config.query.clone()),("categories".into(),self.config.categories.clone()),("purity".into(),"100".into()),("atleast".into(),self.config.resolution.clone()),];
 if !self.config.search.is_empty() { let url=reqwest::Url::parse(&self.config.search)?; if url.scheme()!="https" || url.host_str()!=Some("wallhaven.cc") || !matches!(url.path(),"/search"|"/api/v1/search") {bail!("Use a Wallhaven search URL")}; params=url.query_pairs().filter(|(k,_)|matches!(k.as_ref(),"q"|"categories"|"purity"|"atleast"|"resolutions"|"ratios"|"colors"|"sorting"|"order"|"topRange"|"seed")).map(|(k,v)|(k.into_owned(),v.into_owned())).collect(); }
 if !params.iter().any(|(k,_)|k=="purity") {params.push(("purity".into(),"100".into()));}
 params.retain(|(_,v)|!v.is_empty());
 if params.iter().any(|(k,v)|k=="sorting"&&v=="random") && !params.iter().any(|(k,_)|k=="seed") {params.push(("seed".into(),seed));}
 let first:Search=self.client.get("https://wallhaven.cc/api/v1/search").query(&params).query(&[("page",1)]).send()?.error_for_status()?.json()?;
 let last=first.meta.last_page.max(1);
 let mut pages=vec![1];
 if last>1 {pages.push(2);}
 while pages.len()<6 && pages.len()<(last as usize) {let page=rng.gen_range(1..=last);if !pages.contains(&page){pages.push(page);}}
 let ranks=history_ranks(&self.state.history);
 let recent:Vec<_>=self.state.history.iter().rev().take(30).filter_map(|name|wallpaper_id(name)).filter_map(|id|self.state.fingerprints.get(id)).copied().collect();
 let mut pool=first.data;
 let mut fallback=Vec::new(); let mut visited=std::collections::HashSet::new(); let mut winner=None;
 let mut full_attempts=0; let mut inspected=0;
 for page in pages {
 if page!=1 {let result:Search=self.client.get("https://wallhaven.cc/api/v1/search").query(&params).query(&[("page",page)]).send()?.error_for_status()?.json()?;pool=result.data;}
 pool.shuffle(&mut rng);
 for w in std::mem::take(&mut pool) {
 if original_name(&w).is_err() || self.state.blacklist.contains(&w.id) || self.state.current.as_deref().and_then(wallpaper_id)==Some(w.id.as_str()) || self.state.queues.values().any(|q|q.id==w.id) || !visited.insert(w.id.clone()){continue}
 if let Some(&rank)=ranks.get(&w.id){fallback.push((rank,w));continue}
 if inspected>=48 || full_attempts>=8 {continue} inspected+=1;
 let fingerprint=if let Some(&f)=self.state.fingerprints.get(&w.id){f}else{let Ok(bytes)=self.fetch(&w.thumbs.small) else{continue};let Ok(f)=visual::fingerprint(&bytes) else{continue};if mode!=Mode::Normal {if let Ok(pair)=scores(&bytes){self.state.scores.insert(w.id.clone(),pair);}}self.state.fingerprints.insert(w.id.clone(),f);f};
 if recent.iter().any(|f|visual::near_duplicate(*f,fingerprint)){continue}
 if mode!=Mode::Normal && !self.state.scores.contains_key(&w.id){let Ok(pair)=self.fetch(&w.thumbs.small).and_then(|b|scores(&b)) else{continue};self.state.scores.insert(w.id.clone(),pair);}
 if mode!=Mode::Normal && !self.state.scores.get(&w.id).is_some_and(|&pair|eligible(mode,pair)){continue}
 if full_attempts>=8 {continue} full_attempts+=1;
 if let Some((bytes,format))=self.verify_candidate(&w,mode){winner=Some((w,bytes,format));break}
 }
 if winner.is_some(){break}
 }
 if winner.is_none(){fallback.sort_by_key(|(rank,_)|*rank);for (_,w) in fallback.into_iter().take(8){if let Some((bytes,format))=self.verify_candidate(&w,mode){winner=Some((w,bytes,format));break}}}
 let Some((selected,bytes,format))=winner else{self.save()?;bail!("No compatible alternative wallpaper found in the sampled results; current wallpaper retained")};
 let _ext=match format {image::ImageFormat::Jpeg=>"jpg",image::ImageFormat::Png=>"png",image::ImageFormat::WebP=>"webp",_=>bail!("Unsupported format")}; let name=original_name(&selected)?; let path=self.cache.join(&name); atomic(&path,&bytes)?; self.state.queues.insert(mode,Queued{search:self.config.search.clone(),id:selected.id.clone(),name,mode,query:self.config.query.clone(),categories:self.config.categories.clone(),resolution:self.config.resolution.clone()}); self.save()?; self.prune_cache()?; Ok(())
 }
}
// Network discovery uses a private staging directory and never writes live state.
fn background_prepare(mode: Mode, manual: bool)->Result<()> {
 let mut snapshot={let _guard=lock()?; let a=App::open()?; if (!manual && a.state.paused) || (a.config.appearance!=Mode::System && a.config.appearance!=mode) || a.state.queues.get(&mode).is_some_and(|q|a.queue_valid(q,mode)){return Ok(())} a};
 let staging=tempfile::tempdir_in(&snapshot.root)?;
 snapshot.root=staging.path().to_owned(); snapshot.cache=staging.path().join("images"); fs::create_dir_all(&snapshot.cache)?;
 snapshot.state.queued=None;
 snapshot.prepare(mode)?;
 let q=snapshot.state.queues.get(&mode).cloned().context("No staged wallpaper")?;
 let _guard=lock()?; let mut live=App::open()?;
 if (!manual && live.state.paused) || (live.config.appearance!=Mode::System && live.config.appearance!=mode) || q.search!=live.config.search || q.query!=live.config.query || q.categories!=live.config.categories || q.resolution!=live.config.resolution || live.state.current.as_deref().and_then(wallpaper_id)==Some(q.id.as_str()) || live.state.history!=snapshot.state.history || live.state.current!=snapshot.state.current || live.state.blacklist.contains(&q.id) || live.state.queues.values().any(|existing|existing.id==q.id) || live.state.queues.get(&mode).is_some_and(|existing|live.queue_valid(existing,mode)){return Ok(())}
 if let Some(f)=snapshot.state.fingerprints.get(&q.id).copied(){live.state.fingerprints.insert(q.id.clone(),f);}
 if let Some(pair)=snapshot.state.scores.get(&q.id).copied(){live.state.scores.insert(q.id.clone(),pair);}
 atomic(&live.cache.join(&q.name),&fs::read(snapshot.cache.join(&q.name))?)?;
 // Merge reusable analysis, not just the winning candidate.
 for (id,f) in snapshot.state.fingerprints { live.state.fingerprints.entry(id).or_insert(f); }
 for (id,pair) in snapshot.state.scores { live.state.scores.entry(id).or_insert(pair); }
 if live.state.fingerprints.len()>5000 { let keep:std::collections::HashSet<_>=live.state.history.iter().filter_map(|name|wallpaper_id(name)).map(str::to_owned).chain(live.state.queues.values().map(|q|q.id.clone())).chain(std::iter::once(q.id.clone())).collect(); live.state.fingerprints.retain(|id,_|keep.contains(id)); live.state.scores.retain(|id,_|keep.contains(id)); }
 live.state.queues.insert(mode,q); live.save()?; live.prune_cache()?; Ok(())
}
fn rotate(manual: bool)->Result<()> { rotate_scheduled(manual,None) }
fn rotate_scheduled(manual: bool, expected: Option<u64>)->Result<()> {
 let mode={let _guard=lock()?; let a=App::open()?; if !manual && a.state.paused{return Ok(())} a.effective()};
 background_prepare(mode,manual)?;
 let _guard=lock()?; let mut a=App::open()?; if expected.is_some_and(|v| scheduling::revision(&a.root).ok()!=Some(v)){return Ok(())} if !manual && a.state.paused{return Ok(())} if a.effective()!=mode || !a.state.queues.get(&mode).is_some_and(|q|a.queue_valid(q,mode)){bail!("Wallpaper preparation invalidated; retry")}; a.next()
}
fn theme_changed()->Result<()> { let _guard=lock()?; let a=App::open()?; if a.state.paused || a.config.appearance!=Mode::System{return Ok(())} let mode=a.effective(); if mode==Mode::Normal{return Ok(())} let compatible=a.state.current.as_ref().and_then(|name|wallpaper_id(name)).and_then(|id|a.state.scores.get(id)).is_some_and(|&(l,d)|eligible(mode,(l,d))); if !compatible{drop(a); drop(_guard); rotate(false)?;} Ok(()) }
fn watch_theme()->Result<()> { let c=zbus::blocking::Connection::session()?; let p=zbus::blocking::Proxy::new(&c,"org.freedesktop.portal.Desktop","/org/freedesktop/portal/desktop","org.freedesktop.portal.Settings")?; let signals=p.receive_signal("SettingChanged")?; for signal in signals { let Ok((namespace,key,_))=signal.body().deserialize::<(String,String,zbus::zvariant::OwnedValue)>() else {continue}; if namespace=="org.freedesktop.appearance" && key=="color-scheme" {if let Err(e)=theme_changed(){eprintln!("Theme change: {e:#}");}} } Ok(()) }
fn lock()->Result<fs::File> { use fs2::FileExt; let d=ProjectDirs::from("","","wallsway").context("No home directory")?; fs::create_dir_all(d.data_dir())?; let f=fs::OpenOptions::new().create(true).truncate(false).read(true).write(true).open(d.data_dir().join("operation.lock"))?; f.lock_exclusive()?; Ok(f) }
fn main()->Result<()> { let cli=Cli::parse(); if matches!(&cli.command,Command::Daemon) {std::thread::spawn(|| loop {if let Err(e)=watch_theme(){eprintln!("Theme watcher: {e:#}");} std::thread::sleep(Duration::from_secs(30));}); return daemon_loop();} if matches!(&cli.command,Command::Next){return rotate(true)} if matches!(&cli.command,Command::Prefetch){let mode={let _guard=lock()?;App::open()?.effective()};return background_prepare(mode,true)} let _guard=lock()?; let mut app=App::open()?; match cli.command {Command::Configure{history_limit,search,appearance,query,resolution,categories,interval_minutes}=>{if categories.len()!=3 || !categories.chars().all(|c|c=='0'||c=='1') || categories=="000" {bail!("Invalid categories")}; if !resolution.is_empty() && !resolution.split_once('x').is_some_and(|(w,h)|w.parse::<u32>().is_ok_and(|v|v>0)&&h.parse::<u32>().is_ok_and(|v|v>0)){bail!("Invalid resolution")}; if !(1..=1440).contains(&interval_minutes){bail!("Invalid interval")}; if let Some(limit)=history_limit {app.state.queues.clear();app.state.queued=None;app.config.history_limit=limit;app.trim_history();app.save()?;} app.config.appearance=appearance;app.config.search=search;app.config.query=query;app.config.resolution=resolution;app.config.categories=categories;let changed=app.config.interval_minutes!=interval_minutes;app.config.interval_minutes=interval_minutes;atomic(&app.config_path,toml::to_string_pretty(&app.config)?.as_bytes())?;if changed {app.reset_schedule()?;}},Command::Prefetch=>app.prefetch()?,Command::Next=>app.next()?,Command::Previous=>{let i=app.state.history_cursor.unwrap_or(app.state.history.len().saturating_sub(1)).checked_sub(1).context("No previous wallpaper")?;let name=app.state.history.get(i).cloned().context("No previous wallpaper")?;app.restore(&name)?;app.state.history_cursor=Some(i);app.save()?;app.reset_schedule()?;app.prune_cache()?},Command::HistoryApply{index,expected_name}=>{let name=app.state.history.get(index).cloned().context("Invalid history index")?;if expected_name.as_ref().is_some_and(|expected|expected!=&name){bail!("History changed; select the wallpaper again")};app.restore(&name)?;app.state.history_cursor=Some(index);app.save()?;app.reset_schedule()?;app.prune_cache()?},Command::HistoryRemove{index,expected_name}=>{if index>=app.state.history.len(){bail!("Invalid history index")};if expected_name.as_ref().is_some_and(|expected|expected!=&app.state.history[index]){bail!("History changed; select the wallpaper again")};app.state.queues.clear();app.state.queued=None;app.state.history.remove(index);app.state.history_cursor=None;app.save()?},Command::HistoryClear=>{app.state.queues.clear();app.state.queued=None;app.state.history.clear();app.state.history_cursor=None;app.save()?},Command::Pause=>{if !app.state.paused {app.state.paused=true;app.save()?;app.reset_schedule()?;}},Command::Resume=>{if app.state.paused {app.state.paused=false;app.save()?;app.reset_schedule()?;}},Command::Status=>println!("Appearance: {:?} (effective {:?})\nPaused: {}\nCurrent: {:?}",app.config.appearance,app.effective(),app.state.paused,app.state.current),Command::Appearance{mode}=>{app.config.appearance=mode;atomic(&app.config_path,toml::to_string_pretty(&app.config)?.as_bytes())?},Command::Favorite=>{let name=app.state.current.clone().context("No wallpaper")?;app.add_favorite(&name)?;},Command::FavoriteAdd{name}=>app.add_favorite(&name)?,Command::FavoriteRemove{name}=>{let name=canonical_name(&name)?;let dir=app.root.join("favorites");for entry in fs::read_dir(dir)?{let entry=entry?;if entry.file_type()?.is_file() && canonical_name(&entry.file_name().to_string_lossy()).ok().as_ref()==Some(&name){fs::remove_file(entry.path())?;}}},Command::FavoriteApply{name}=>{let name=canonical_name(&name)?;let source=app.root.join("favorites").join(&name);let path=app.cache.join(&name);atomic(&path,&fs::read(source)?)?;apply(&path)?;app.state.queues.clear();app.state.queued=None;app.state.current=Some(name.clone());app.state.history.push(name);app.state.history_cursor=None;app.trim_history();app.save()?;app.reset_schedule()?;app.prune_cache()?;},Command::Blacklist=>{let name=app.state.current.clone().context("No wallpaper")?;app.state.blacklist.push(wallpaper_id(&name).context("Invalid wallpaper ID")?.into());app.save()?;drop(app);drop(_guard);return rotate(true)},Command::Daemon=>unreachable!()} Ok(()) }


// Only the tiny revision file is polled; configuration and history are loaded on changes.
fn daemon_loop()->Result<()> {
    use std::time::Instant;
    let (root, mut revision, paused, interval) = schedule_snapshot()?;
    let mut timer = scheduling::Timer::new(paused, interval, Instant::now(), true);
    let (tx, rx) = std::sync::mpsc::sync_channel::<()>(1);
    std::thread::spawn(move || {
        while rx.recv().is_ok() {
            let modes = (|| -> Result<Vec<Mode>> {
                let _guard=lock()?; let a=App::open()?;
                Ok(if a.state.paused {vec![]} else if a.config.appearance==Mode::System {vec![a.effective(),Mode::Light,Mode::Dark]} else {vec![a.effective()]})
            })();
            match modes { Ok(modes)=>for mode in modes {if let Err(e)=background_prepare(mode,false){eprintln!("Prefetch {mode:?}: {e:#}");}}, Err(e)=>eprintln!("Prefetch: {e:#}") }
        }
    });
    loop {
        if scheduling::revision(&root)? != revision {
            let (_, next, paused, interval)=schedule_snapshot()?;
            revision=next;
            timer=scheduling::Timer::new(paused,interval,Instant::now(),false);
            if !paused {let _=tx.try_send(());}
        }
        if timer.due(Instant::now()) {
            let success=match rotate_scheduled(false,Some(revision)){Ok(())=>true,Err(e)=>{eprintln!("Rotation: {e:#}");false}};
            let (_, next, paused, interval)=schedule_snapshot()?;
            // A successful application or an intervening user action publishes a new revision.
            let delay=if success || next!=revision {interval} else {Duration::from_secs(60)};
            revision=next;
            timer=scheduling::Timer::new(paused,delay,Instant::now(),false);
            if !paused {let _=tx.try_send(());}
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}
fn schedule_snapshot()->Result<(PathBuf,u64,bool,Duration)> {
    let _guard=lock()?; let a=App::open()?;
    Ok((a.root.clone(),scheduling::revision(&a.root)?,a.state.paused,Duration::from_secs(a.config.interval_minutes.clamp(1,1440)*60)))
}
