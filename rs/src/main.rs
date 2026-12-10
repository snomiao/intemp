//! Rust handles empty scans and one local template. Bun-specific startup,
//! includes, ambiguous glob results and richer templates use the shipped JS.
mod js_fallback;

use js_fallback::HandBack;
use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};

struct Render {
    name: String,
    output: File,
    text: String,
    slots: usize,
}

fn runtime_configured(cwd: &Path) -> bool {
    if [
        "INTEMP_NO_NATIVE",
        "BUN_OPTIONS",
        "NODE_OPTIONS",
        "DOTENV_CONFIG_PATH",
        "DOTENV_CONFIG_DEBUG",
        "DOTENV_CONFIG_ENCODING",
    ]
    .iter()
    .any(|k| env::var_os(k).is_some())
    {
        return true;
    }
    if ["HOME", "USERPROFILE", "XDG_CONFIG_HOME"]
        .iter()
        .filter_map(env::var_os)
        .any(|dir| {
            PathBuf::from(dir)
                .join(".bunfig.toml")
                .try_exists()
                .unwrap_or(true)
        })
    {
        return true;
    }
    [
        "bunfig.toml",
        ".env",
        ".env.local",
        ".env.development",
        ".env.development.local",
        ".env.production",
        ".env.production.local",
        ".env.test",
        ".env.test.local",
    ]
    .iter()
    .any(|name| cwd.join(name).try_exists().unwrap_or(true))
}

fn single_template(cwd: &Path) -> Result<Option<String>, HandBack> {
    let mut found = None;
    let mut dirs = vec![cwd.to_owned()];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(&dir).map_err(|_| HandBack)? {
            let entry = entry.map_err(|_| HandBack)?;
            let filename = entry.file_name();
            let name = filename.to_str().ok_or(HandBack)?;
            if name.starts_with('.') {
                continue;
            } // glob's default dot=false
            let ty = entry.file_type().map_err(|_| HandBack)?;
            if ty.is_symlink() {
                return Err(HandBack);
            }
            if !name.contains(".intemp.") && name.to_ascii_lowercase().contains(".intemp.") {
                return Err(HandBack); // glob can fold case on macOS and Windows
            }
            if name.contains(".intemp.") {
                if found.is_some()
                    || dir != cwd
                    || !ty.is_file()
                    || !name
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_'))
                {
                    return Err(HandBack);
                }
                found = Some(name.to_owned());
            }
            if ty.is_dir() {
                dirs.push(entry.path());
            }
        }
    }
    Ok(found)
}

fn prepare() -> Result<Option<Render>, HandBack> {
    let cwd = env::current_dir().map_err(|_| HandBack)?;
    if runtime_configured(&cwd) {
        return Err(HandBack);
    }
    let Some(input) = single_template(&cwd)? else {
        return Ok(None);
    };
    if io::stdout().is_terminal() || env::var_os("FORCE_COLOR").is_some() {
        return Err(HandBack);
    }
    let name = input.replacen(".intemp", "", 1);
    let template = fs::read_to_string(cwd.join(input)).map_err(|_| HandBack)?;
    let mut remaining = template.as_str();
    let mut text = String::with_capacity(template.len());
    let mut slots = 0;
    while let Some((prefix, rest)) = remaining.split_once("${{") {
        let (slot, tail) = rest.split_once("}}").ok_or(HandBack)?;
        if !slot.is_ascii() || slot.contains(['\r', '\n']) {
            return Err(HandBack);
        }
        let var = slot.trim().strip_prefix("env.").unwrap_or(slot.trim());
        if var.is_empty() || !var.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
            return Err(HandBack);
        }
        let value = env::var(var).map_err(|_| HandBack)?;
        text.push_str(prefix);
        text.push_str(&value);
        remaining = tail;
        slots += 1;
    }
    text.push_str(remaining);

    let path = cwd.join(&name);
    let mut open = OpenOptions::new();
    open.write(true);
    match fs::symlink_metadata(&path) {
        Ok(meta) if meta.is_file() => (),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            open.create_new(true);
        }
        _ => return Err(HandBack),
    }
    // Open only after every slot and path is known. An unwritable target
    // returns to JavaScript with its original bytes and diagnostics.
    let output = open.open(path).map_err(|_| HandBack)?;
    Ok(Some(Render {
        name,
        output,
        text,
        slots,
    }))
}

fn emit(render: Option<Render>) -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    if let Some(mut r) = render {
        writeln!(stdout, "[ \"{}\" ]", r.name)?;
        r.output.set_len(0)?;
        r.output.write_all(r.text.as_bytes())?;
        writeln!(stdout, "{} {}", r.name, r.slots)
    } else {
        writeln!(stdout, "[]")
    }
}

fn main() {
    if let Some(render) = js_fallback::attempt(prepare) {
        if let Err(error) = emit(render) {
            eprintln!("intemp: {error}");
            std::process::exit(1);
        }
    } else {
        js_fallback::run("bin/intemp.mjs")
    }
}
