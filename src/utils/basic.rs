use std::{
    fs,
    fs::{DirEntry, FileType},
    io,
    path::{Path, PathBuf},
};

use chrono::Local;
use ratatui::{layout::Rect, text::Text};

pub fn calculate_tab_areas(area: Rect) -> Vec<Rect> {
    const NAMES: [&str; 6] = [
        "Main",
        "Keybinds",
        "Animations",
        "Windows",
        "Input",
        "Laptop",
    ];

    let mut x: u16 = area.x;

    NAMES.iter().map(|name: &&str| {
        let width: u16 = name.len() as u16 + 2;

        let rect: Rect = Rect::new(
            x,
            area.y,
            width,
            area.height,
        );

        x += width + 1;

        rect
    }).collect()
}

pub fn get_conf_dir() -> PathBuf{
    match dirs::config_dir() {
        Some(t) =>{
            t
        }
        None => {
            panic!("Failed to get config files!")
        }
    }
}

pub fn get_hypr_dir() -> PathBuf {
    get_conf_dir().join("hypr")
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> io::Result<()> {
    fs::create_dir_all(dst)?;

    for entry in fs::read_dir(src)? {
        let entry: DirEntry = entry?;
        let src_path: PathBuf = entry.path();
        let dst_path: PathBuf = dst.join(entry.file_name());

        if src_path.is_dir() {
            copy_dir_recursive(&src_path, &dst_path)?;
        } else if src_path.is_file() {
            fs::copy(&src_path, &dst_path)?;
        }
    }

    Ok(())
}

pub fn backup(popup: &mut Option<Text<'_>>) -> io::Result<()> {
    let config_dir: PathBuf = dirs::config_dir().ok_or(std::io::ErrorKind::NotFound)?;
    let source: PathBuf = config_dir.join("hypr");
    let backup: PathBuf = config_dir.join("hypr-backup/".to_string() + &Local::now().format("%Y-%m-%d").to_string() + ".bak");
    copy_dir_recursive(&source, &backup)?;
    *popup = Some(Text::from(format!("Succesfully saved config to\n{}", backup.to_string_lossy())));

    Ok(())
}

pub fn get_configs(dir: &Path) -> Vec<PathBuf> {
    match find_configs(dir){
        Ok(t) => {t},
        Err(e) => {
            eprintln!("Failed to get config files: {e}");
            Vec::new()
        }
    }
}

fn find_configs(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files: Vec<PathBuf> = Vec::new();

    for entry in fs::read_dir(dir)? {
        let entry: DirEntry = entry?;
        let path: PathBuf = entry.path();
        let file_type: FileType = entry.file_type()?;

        if file_type.is_dir() {
            files.extend(find_configs(&path)?);
        } else if file_type.is_file() && path.extension().is_some_and(|ext| ext == "lua")
        {
            files.push(path);
        }
    }

    Ok(files)
}