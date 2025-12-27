use std::path::Path;

pub fn get_filename(path: Option<&str>) -> &str {
    match path {
        Some(p) => Path::new(p).file_name().and_then(|n| n.to_str()).unwrap_or(""),
        None => "",
    }
}

pub fn get_directory(path: Option<&str>) -> String {
    match path {
        Some(p) => {
            let path_obj = Path::new(p);
            match path_obj.parent() {
                Some(parent) => parent.to_string_lossy().to_string() + "/",
                None => "".to_string(),
            }
        }
        None => "".to_string(),
    }
}

pub fn get_file_extension(path: Option<&str>) -> &str {
    match path {
        Some(p) => Path::new(p).extension().and_then(|e| e.to_str()).unwrap_or(""),
        None => "",
    }
}
