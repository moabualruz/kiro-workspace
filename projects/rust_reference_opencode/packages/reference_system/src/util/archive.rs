use std::path::Path;
use std::process::Command;

pub mod archive {
    pub async fn extract_zip(zip_path: &str, dest_dir: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if cfg!(target_os = "windows") {
            let zip_path = Path::new(zip_path).canonicalize()?;
            let dest_dir = Path::new(dest_dir).canonicalize()?;

            let cmd = format!(
                "$global:ProgressPreference = 'SilentlyContinue'; Expand-Archive -Path '{}' -DestinationPath '{}' -Force",
                zip_path.display(),
                dest_dir.display()
            );

            Command::new("powershell")
                .args(&["-NoProfile", "-NonInteractive", "-Command", &cmd])
                .output()?;
        } else {
            Command::new("unzip")
                .args(&["-o", "-q", zip_path, "-d", dest_dir])
                .output()?;
        }

        Ok(())
    }
}
