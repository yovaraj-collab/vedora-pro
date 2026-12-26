use crate::brand;

/// Open one of the fixed product links in the system browser.
/// Takes an id, not a URL, so the UI can never launch an arbitrary address.
#[tauri::command]
pub async fn cmd_open_link(app: tauri::AppHandle, id: String) -> Result<(), String> {
    let url = brand::link(&id).ok_or_else(|| format!("Unknown link: {id}"))?;

    #[cfg(target_os = "android")]
    {
        crate::android::bridge(&app).open_url(url)
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = app;
        #[cfg(windows)]
        let launcher = "explorer.exe";
        #[cfg(target_os = "macos")]
        let launcher = "open";
        #[cfg(all(unix, not(target_os = "macos")))]
        let launcher = "xdg-open";
        std::process::Command::new(launcher)
            .arg(url)
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("Could not open the browser: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use crate::brand;

    #[test]
    fn product_links_are_https() {
        for id in ["author", "coffee", "upstream"] {
            assert!(brand::link(id).unwrap().starts_with("https://"));
        }
        assert!(brand::link("https://example.com").is_none());
    }
}
