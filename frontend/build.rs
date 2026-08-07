use std::fs;
use std::path::PathBuf;

fn main() {
    let assets_dir = PathBuf::from("assets");
    let out_dir = std::env::var("OUT_DIR").unwrap();
    let dest = PathBuf::from(&out_dir).join("audio_bytes_generated.rs");

    // Re-run if any wav file is added/removed
    println!("cargo:rerun-if-changed=assets");

    let mut wav_words: Vec<String> = fs::read_dir(&assets_dir)
        .expect("assets/ directory not found")
        .filter_map(|e| {
            let path = e.ok()?.path();
            if path.extension()?.to_str()? == "wav" {
                let stem = path.file_stem()?.to_str()?.to_string();
                println!("cargo:rerun-if-changed=assets/{}.wav", stem);
                Some(stem)
            } else {
                None
            }
        })
        .collect();

    wav_words.sort();

    let mut arms = String::new();
    for word in &wav_words {
        arms.push_str(&format!(
            "        {:?} => Some(include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/assets/{}.wav\"))),\n",
            word, word
        ));
    }

    let code = format!(
        "pub fn audio_bytes(word: &str) -> Option<&'static [u8]> {{\n    match word {{\n{}        _ => None,\n    }}\n}}\n",
        arms
    );

    fs::write(&dest, code).unwrap();
}
