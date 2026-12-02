// SPDX-License-Identifier: GPL-3.0-or-later
use std::path::Path;

use tauri::{AppHandle, Manager};

use crate::cache::FileResult;
use crate::paths;
use crate::transfer::Transfers;

/// Shipped with the app: the etawen.dev release URL sits behind a Cloudflare challenge,
/// so downloading it at run time is unreliable.
const PAYLOAD: &[u8] = include_bytes!("../../assets/np-fake-signin-ps5.elf");
const SIZE: u64 = 121552;
const SHA256: &str = "9ec8562b3e3f6508071e280037e225371d8a6c297e74b8ae4d240e357ee38eca";

pub fn fetch_into(root: &Path) -> Result<FileResult, String> {
    let destination = paths::fakesignin_file(root);
    let dir = destination
        .parent()
        .ok_or("invalid fake-sign-in cache path")?;
    std::fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    std::fs::write(&destination, PAYLOAD).map_err(|error| format!("fakesignin: {error}"))?;
    Ok(FileResult {
        label: "v1.4".into(),
        path: destination.display().to_string(),
        size: SIZE,
        digest: SHA256.into(),
    })
}

#[tauri::command]
pub async fn fetch_fakesignin(app: AppHandle) -> Result<FileResult, String> {
    let root = paths::data_dir(&app)?;
    app.state::<Transfers>().start();
    fetch_into(&root)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::digest;

    #[test]
    fn ships_the_pinned_asset() {
        assert_eq!(PAYLOAD.len() as u64, SIZE);
        let root = std::env::temp_dir().join(format!("y2jb-signin-{}", std::process::id()));
        std::fs::remove_dir_all(&root).ok();

        let result = fetch_into(&root).expect("write failed");

        assert_eq!(result.size, SIZE);
        assert_eq!(
            digest::sha256_file(Path::new(&result.path)).unwrap(),
            SHA256
        );
        std::fs::remove_dir_all(&root).ok();
    }
}
