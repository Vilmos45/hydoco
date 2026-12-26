use std::{
    fs,
    io,
    path::{Path, PathBuf},
};

use chrono::Local;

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
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());

        if src_path.is_dir() {
            copy_dir_recursive(&src_path, &dst_path)?;
        } else if src_path.is_file() {
            fs::copy(&src_path, &dst_path)?;
        }
    }

    Ok(())
}

pub fn backup() -> io::Result<()> {
    let config_dir = dirs::config_dir()
        .ok_or(std::io::ErrorKind::NotFound)?;

    let source = config_dir.join("hypr");
    let backup = config_dir.join("hypr-backup/".to_string() + &Local::now().format("%Y-%m-%d").to_string() + ".bak");

    copy_dir_recursive(&source, &backup)?;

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
    let mut files = Vec::new();

    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let file_type = entry.file_type()?;

        if file_type.is_dir() {
            files.extend(find_configs(&path)?);
        } else if file_type.is_file() && path.extension().is_some_and(|ext| ext == "lua")
        {
            files.push(path);
        }
    }

    Ok(files)
}