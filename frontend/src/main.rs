use dioxus::prelude::*;
use js_sys::Math;

// Embedded at compile time — no network request needed.
const WORDS_TSV: &str = include_str!("early-reading-words.tsv");

#[derive(Clone, PartialEq)]
struct WordEntry {
    word: String,
    image_url: String,
}

fn load_words() -> Vec<WordEntry> {
    WORDS_TSV
        .lines()
        .skip(1) // skip header
        .filter_map(|line| {
            let mut cols = line.splitn(2, '\t');
            let word = cols.next()?.trim().to_string();
            let url = cols.next()?.trim().to_string();
            if word.is_empty() || url.is_empty() {
                return None;
            }
            Some(WordEntry { word, image_url: url })
        })
        .collect()
}

fn random_index(len: usize) -> usize {
    (Math::random() * len as f64).floor() as usize
}

fn main() {
    dioxus::launch(App);
}

fn App() -> Element {
    let all_words = load_words();
    // Precompute counts per length so closures don't need to capture all_words
    let count_3 = all_words.iter().filter(|w| w.word.len() == 3).count();
    let count_4 = all_words.iter().filter(|w| w.word.len() == 4).count();
    let counts = [count_3, count_4];

    let mut filter_len = use_signal(|| 3usize);

    let filtered: Vec<WordEntry> = all_words
        .iter()
        .filter(|w| w.word.len() == *filter_len.read())
        .cloned()
        .collect();

    let mut current_idx = use_signal(|| 0usize);

    let filtered_len = filtered.len();
    let entry = &filtered[(*current_idx.read()).min(filtered_len.saturating_sub(1))];
    let word = entry.word.clone();
    let image_url = entry.image_url.clone();

    rsx! {
        style { {STYLES} }

        head {
            meta { name: "viewport", content: "width=device-width, initial-scale=1.0" }
        }

        div { class: "page",

            // Filter radio buttons
            div { class: "filter-group",
                for (i, len) in [3usize, 4usize].iter().enumerate() {
                    {
                        let len = *len;
                        let count = counts[i];
                        rsx! {
                            label { class: if *filter_len.read() == len { "filter-label active" } else { "filter-label" },
                                input {
                                    r#type: "radio",
                                    name: "word-length",
                                    checked: *filter_len.read() == len,
                                    onchange: move |_| {
                                        filter_len.set(len);
                                        current_idx.set(random_index(count));
                                    },
                                }
                                "{len} letters"
                            }
                        }
                    }
                }
            }

            // Image
            div { class: "image-container",
                img {
                    src: "{image_url}",
                    alt: "{word}",
                    class: "word-image",
                }
            }

            // Letter boxes
            div { class: "letters",
                for ch in word.chars() {
                    div { class: "letter-box",
                        span { class: "letter", "{ch}" }
                    }
                }
            }

            // Next button
            button {
                class: "next-btn",
                onclick: move |_| {
                    current_idx.set(random_index(filtered_len));
                },
                "Next Word →"
            }
        }
    }
}

const STYLES: &str = r#"
*, *::before, *::after { box-sizing: border-box; margin: 0; padding: 0; }

html {
    /* Prevent font size inflation on iOS */
    -webkit-text-size-adjust: 100%;
}

body {
    font-family: 'Segoe UI', Arial, sans-serif;
    background: #fdf6e3;
    min-height: 100dvh;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: env(safe-area-inset-top) env(safe-area-inset-right)
             env(safe-area-inset-bottom) env(safe-area-inset-left);
}

.page {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: clamp(1rem, 4vw, 2.5rem);
    padding: clamp(1rem, 4vw, 2rem);
    width: 100%;
    min-height: 100dvh;
}

/* Image — square, fills most of narrow screens, capped on wide ones */
.image-container {
    width: clamp(220px, 72vw, 420px);
    height: clamp(220px, 72vw, 420px);
    border-radius: clamp(16px, 4vw, 24px);
    overflow: hidden;
    box-shadow: 0 8px 32px rgba(0,0,0,0.18);
    background: #fff;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
}

.word-image {
    width: 100%;
    height: 100%;
    object-fit: cover;
}

/* Letter row — wraps if word is very long */
.letters {
    display: flex;
    gap: clamp(0.4rem, 2vw, 1rem);
    flex-wrap: wrap;
    justify-content: center;
    max-width: 100%;
    padding: 0 0.5rem;
}

/* Each letter box scales with viewport, stays square */
.letter-box {
    width: clamp(56px, 16vw, 110px);
    height: clamp(56px, 16vw, 110px);
    background: #fff;
    border: clamp(3px, 0.8vw, 5px) solid #f4a261;
    border-radius: clamp(10px, 3vw, 16px);
    display: flex;
    align-items: center;
    justify-content: center;
    box-shadow: 0 4px 12px rgba(0,0,0,0.10);
}

.letter {
    font-size: clamp(32px, 10vw, 72px);
    font-weight: 800;
    color: #264653;
    text-transform: lowercase;
    line-height: 1;
    user-select: none;
}

/* Button — large tap target for small fingers */
.next-btn {
    padding: clamp(0.65rem, 2.5vw, 0.9rem) clamp(1.5rem, 6vw, 3rem);
    font-size: clamp(1rem, 4vw, 1.35rem);
    font-weight: 700;
    background: #e76f51;
    color: #fff;
    border: none;
    border-radius: 50px;
    cursor: pointer;
    box-shadow: 0 4px 14px rgba(231,111,81,0.35);
    transition: transform 0.12s, box-shadow 0.12s;
    /* Minimum 48px tap target recommended by Apple/Google */
    min-height: 48px;
    touch-action: manipulation;
}

.next-btn:hover  { transform: translateY(-2px); box-shadow: 0 6px 18px rgba(231,111,81,0.45); }
.next-btn:active { transform: translateY(1px);  box-shadow: 0 2px 6px  rgba(231,111,81,0.30); }

/* Filter radio group */
.filter-group {
    display: flex;
    gap: clamp(0.5rem, 3vw, 1rem);
}

.filter-label {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    padding: 0.5rem 1.2rem;
    border-radius: 50px;
    border: 2px solid #f4a261;
    background: #fff;
    font-size: clamp(0.9rem, 3.5vw, 1.1rem);
    font-weight: 600;
    color: #264653;
    cursor: pointer;
    transition: background 0.15s, color 0.15s;
    min-height: 44px;
    touch-action: manipulation;
}

.filter-label input[type="radio"] {
    accent-color: #e76f51;
    width: 18px;
    height: 18px;
    cursor: pointer;
}

.filter-label.active {
    background: #f4a261;
    color: #fff;
    border-color: #f4a261;
}


@media (min-width: 600px) {
    .page { gap: 2rem; }
    .letter-box { border-width: 4px; }
}
"#;

