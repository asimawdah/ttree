use clap::Parser;
use owo_colors::OwoColorize;
use std::{fs, path::{Path,PathBuf}, process::ExitCode};

#[derive(Parser)]
#[command(name="ttree", version, about="A colorful directory tree viewer")]
struct Args {
    /// Root directory to inspect
    #[arg(default_value=".")]
    path: PathBuf,
    /// Maximum directory depth (root is depth zero)
    #[arg(short='L', long="level", default_value_t=usize::MAX)]
    level: usize,
    /// Include hidden files and directories
    #[arg(short='a', long)]
    all: bool,
    /// Include files in the output
    #[arg(short='d', long="dirs-only")]
    dirs_only: bool,
    /// Follow symbolic links
    #[arg(short='f', long)]
    follow_links: bool,
    /// Disable colors
    #[arg(long)]
    no_color: bool,
}
struct Counts { dirs:usize, files:usize }
fn label(path:&Path,is_dir:bool,no_color:bool)->String {
    let name=path.file_name().unwrap_or(path.as_os_str()).to_string_lossy();
    if no_color { return if is_dir {format!("{name}/")}else{name.into_owned()}; }
    if is_dir {format!("{}/",name.blue().bold())}
    else if path.extension().is_some_and(|e|["rs","toml","py","js","ts","go","c","h","json","yaml","yml","md"].contains(&e.to_string_lossy().to_lowercase().as_str())) {name.cyan().to_string()}
    else {name.to_string()}
}
fn walk(path:&Path,prefix:&str,depth:usize,args:&Args,counts:&mut Counts)->std::io::Result<()> {
    if depth>args.level { return Ok(()); }
    let mut entries=fs::read_dir(path)?.filter_map(Result::ok).filter(|e|args.all||!e.file_name().to_string_lossy().starts_with('.')).collect::<Vec<_>>();
    entries.sort_by_key(|e|(!e.file_type().map(|t|t.is_dir()).unwrap_or(false),e.file_name()));
    if args.dirs_only { entries.retain(|e|e.file_type().map(|t|t.is_dir()).unwrap_or(false)); }
    let len=entries.len();
    for (i,e) in entries.into_iter().enumerate() {
        let last=i+1==len; let connector=if last {"└── "}else{"├── "};
        let ft=e.file_type()?; let is_link=ft.is_symlink();
        let is_dir=ft.is_dir() || (is_link && args.follow_links && e.path().is_dir());
        if is_dir {counts.dirs+=1;}else{counts.files+=1;}
        let mut name=label(&e.path(),is_dir,args.no_color);
        if is_link { let target=fs::read_link(e.path()).unwrap_or_default(); name=format!("{name} -> {}",target.display()); }
        println!("{prefix}{connector}{name}");
        if is_dir && depth<args.level {
            let next=if last {format!("{prefix}    ")}else{format!("{prefix}│   ")};
            walk(&e.path(),&next,depth+1,args,counts)?;
        }
    }
    Ok(())
}
fn main()->ExitCode {
    let args=Args::parse();
    if !args.path.is_dir(){eprintln!("ttree: '{}' is not a directory",args.path.display());return ExitCode::FAILURE;}
    let root=if args.no_color {args.path.display().to_string()}else{args.path.display().to_string().bold().to_string()};
    println!("{root}");
    let mut counts=Counts{dirs:0,files:0};
    match walk(&args.path,"",1,&args,&mut counts) {
        Ok(())=>{println!("\n{} directories, {} files",counts.dirs,counts.files);ExitCode::SUCCESS}
        Err(e)=>{eprintln!("ttree: {e}");ExitCode::FAILURE}
    }
}
