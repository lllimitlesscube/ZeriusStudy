use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

// Allowlist of public client configuration keys safe to embed in Windows, Android, and Web builds.
// Secret keys (e.g. SUPABASE_SERVICE_ROLE_KEY) are intentionally excluded.
const PUBLIC_KEYS: &[&str] = &["SUPABASE_URL", "SUPABASE_ANON_KEY", "SHARE_BASE_URL"];

fn main() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default());
    let env_path = manifest_dir.join("..").join("..").join(".env");

    println!("cargo:rerun-if-changed={}", env_path.display());
    for key in PUBLIC_KEYS {
        println!("cargo:rerun-if-env-changed={key}");
    }

    let mut file_vars: HashMap<String, String> = HashMap::new();
    if let Ok(content) = fs::read_to_string(&env_path) {
        for raw_line in content.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let key = k.trim();
                let mut val = v.trim();
                if (val.starts_with('"') && val.ends_with('"'))
                    || (val.starts_with('\'') && val.ends_with('\''))
                {
                    if val.len() >= 2 {
                        val = &val[1..val.len() - 1];
                    }
                }
                if PUBLIC_KEYS.contains(&key) {
                    file_vars.insert(key.to_string(), val.to_string());
                }
            }
        }
    }

    for key in PUBLIC_KEYS {
        if let Ok(existing) = std::env::var(key) {
            if !existing.trim().is_empty() {
                continue;
            }
        }
        if let Some(val) = file_vars.get(*key) {
            if !val.trim().is_empty() {
                println!("cargo:rustc-env={key}={}", val.trim());
            }
        }
    }
}
