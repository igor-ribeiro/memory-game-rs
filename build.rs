//! Turns `themes/<id>/{theme.json, sprite.*}` into the `THEMES` list used by `src/theme.rs`.
//! To add a theme, add a folder. A sprite is a single row of square cards.

use std::{env, fs, path::Path};

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    name: Names,
    #[serde(default = "enabled")]
    enabled: bool,
}

/// In each language of `src/text.rs`.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Names {
    pt: String,
    en: String,
}

fn enabled() -> bool {
    true
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=themes");

    // Disabled themes are still validated.
    let mut themes: Vec<_> = fs::read_dir("themes")
        .expect("themes/ folder")
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir())
        .filter_map(|dir| read_theme(&dir))
        .collect();
    themes.sort(); // by id: each language has its own order
    assert!(!themes.is_empty(), "themes/ has no enabled themes");

    let body = themes.concat();
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("themes.rs");
    fs::write(out, format!("pub static THEMES: &[Theme] = &[\n{body}];\n")).unwrap();
}

/// Returns the theme's Rust literal, or `None` when it's disabled.
fn read_theme(dir: &Path) -> Option<String> {
    let at = dir.display();
    let id = dir.file_name().unwrap().to_str().unwrap();
    assert!(
        id.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
        "{at}: folder names can only have a-z, 0-9 and -"
    );

    let json = fs::read_to_string(dir.join("theme.json"))
        .unwrap_or_else(|e| panic!("{at}/theme.json: {e}"));
    let Manifest { name, enabled } =
        serde_json::from_str(&json).unwrap_or_else(|e| panic!("{at}/theme.json: {e}"));
    let Names { pt, en } = name;
    for (lang, name) in [("pt", &pt), ("en", &en)] {
        assert!(
            !name.trim().is_empty(),
            "{at}/theme.json: the {lang:?} name is empty"
        );
    }

    let file = ["jpg", "jpeg", "png", "webp"]
        .iter()
        .map(|ext| format!("sprite.{ext}"))
        .find(|file| dir.join(file).exists())
        .unwrap_or_else(|| panic!("{at}: missing sprite.jpg, .jpeg, .png or .webp"));
    let sprite = format!("themes/{id}/{file}");

    let size = imagesize::size(&sprite).unwrap_or_else(|e| panic!("{sprite}: {e}"));
    assert!(
        size.width % size.height == 0 && size.width / size.height >= 2,
        "{sprite}: {}x{} is not a single row of 2 or more square cards",
        size.width,
        size.height
    );
    let pairs = size.width / size.height;

    let code = format!(
        "    Theme {{ id: {id:?}, pt: {pt:?}, en: {en:?}, sprite: {sprite:?}, pairs: {pairs} }},\n"
    );
    enabled.then_some(code)
}
