use std::collections::HashMap;
use std::collections::hash_map::RandomState;
use std::env;
use std::fs;
use std::hash::{BuildHasher, Hasher};
use std::path::Path;

const DEV_FALLBACK_SECRET: &str = "dev-only-app-secret-change-me-32b";
const DEFAULT_DEV_API_URL: &str = "http://localhost:3000";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-env-changed=APP_SECRET");
    println!("cargo:rerun-if-env-changed=API_BASE_URL");
    println!("cargo:rerun-if-changed=.env");
    println!("cargo:rerun-if-changed=../utils/ui.toml");

    let dotenv = load_dotenv(Path::new(".env"));
    let is_release = env::var("PROFILE").as_deref() == Ok("release");

    let secret = read_var("APP_SECRET", &dotenv);
    let secret = match secret {
        Some(s) if !s.is_empty() => {
            if is_release && s.len() < 32 {
                panic!("APP_SECRET must be at least 32 characters in release builds");
            }
            s
        }
        _ if is_release => {
            panic!(
                "APP_SECRET must be set via environment variable or app/.env for release builds"
            );
        }
        _ => {
            println!(
                "cargo:warning=APP_SECRET not set; using development fallback secret (never used in release)"
            );
            DEV_FALLBACK_SECRET.to_string()
        }
    };

    let api_base_url = match read_var("API_BASE_URL", &dotenv) {
        Some(url) if !url.is_empty() => url,
        _ => {
            if is_release {
                println!(
                    "cargo:warning=API_BASE_URL not set for release build; defaulting to {DEFAULT_DEV_API_URL}"
                );
            }
            DEFAULT_DEV_API_URL.to_string()
        }
    };

    write_obfuscated_secret(&secret, &api_base_url)?;

    gpui_pages::build()
}

fn read_var(key: &str, dotenv: &HashMap<String, String>) -> Option<String> {
    env::var(key)
        .ok()
        .filter(|v| !v.is_empty())
        .or_else(|| dotenv.get(key).cloned())
}

fn load_dotenv(path: &Path) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Ok(contents) = fs::read_to_string(path) else {
        return map;
    };

    for raw_line in contents.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let key = k.trim();
        let mut val = v.trim();
        if (val.starts_with('"') && val.ends_with('"') && val.len() >= 2)
            || (val.starts_with('\'') && val.ends_with('\'') && val.len() >= 2)
        {
            val = &val[1..val.len() - 1];
        }
        if !key.is_empty() {
            map.insert(key.to_string(), val.to_string());
        }
    }
    map
}

fn random_mask(len: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(len);
    let mut counter: u64 = 0;
    while out.len() < len {
        let state = RandomState::new();
        let mut hasher = state.build_hasher();
        hasher.write_u64(counter);
        let chunk = hasher.finish().to_le_bytes();
        let take = (len - out.len()).min(chunk.len());
        out.extend_from_slice(&chunk[..take]);
        counter = counter.wrapping_add(1);
    }
    out
}

fn write_obfuscated_secret(
    secret: &str,
    api_base_url: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let secret_bytes = secret.as_bytes();
    let mask = random_mask(secret_bytes.len());
    let cipher: Vec<u8> = secret_bytes
        .iter()
        .enumerate()
        .map(|(i, &b)| b ^ mask[i] ^ ((i as u8).wrapping_mul(0x9E).wrapping_add(0x37)))
        .collect();

    let out_dir = env::var("OUT_DIR")?;
    let dest = Path::new(&out_dir).join("app_secret.rs");

    let generated = format!(
        r#"pub const DEFAULT_API_BASE_URL: &str = {api_base_url:?};

const SECRET_CIPHER: &[u8] = &{cipher:?};
const SECRET_MASK: &[u8] = &{mask:?};

#[inline(never)]
pub(crate) fn reveal_app_secret() -> zeroize::Zeroizing<Vec<u8>> {{
    let cipher = std::hint::black_box(SECRET_CIPHER);
    let mask = std::hint::black_box(SECRET_MASK);
    let mut out = Vec::with_capacity(cipher.len());
    for i in 0..cipher.len() {{
        let salt = (i as u8).wrapping_mul(0x9E).wrapping_add(0x37);
        let b = std::hint::black_box(cipher[i]) ^ std::hint::black_box(mask[i]) ^ salt;
        out.push(b);
    }}
    zeroize::Zeroizing::new(out)
}}
"#,
    );

    fs::write(dest, generated)?;
    Ok(())
}
