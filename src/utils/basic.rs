use std::fs;
use std::io;
use std::path::Path;
use chrono::Local;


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