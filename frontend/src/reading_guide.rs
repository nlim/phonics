use dioxus::prelude::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(inline_js = r#"
function clearSpeakingHighlights() {
    if (typeof document === 'undefined') return;
    document.querySelectorAll('.is-speaking').forEach((el) => {
        el.classList.remove('is-speaking');
    });
}

export function speak_text(text, rate) {
    if (typeof window === 'undefined' || !('speechSynthesis' in window)) return;
    const synth = window.speechSynthesis;
    synth.cancel();
    clearSpeakingHighlights();
    const trimmed = text.trim();
    if (!trimmed) return;
    const utterance = new SpeechSynthesisUtterance(trimmed);
    utterance.rate = rate;
    utterance.pitch = 1.0;
    synth.speak(utterance);
}

export function speak_sequence(containerId, stepsJoined, textsJoined, rate) {
    if (typeof window === 'undefined' || !('speechSynthesis' in window)) return;
    const synth = window.speechSynthesis;
    synth.cancel();
    clearSpeakingHighlights();

    const steps = stepsJoined ? stepsJoined.split('||') : [];
    const texts = textsJoined ? textsJoined.split('||') : [];
    const count = Math.min(steps.length, texts.length);
    if (count === 0) return;

    const runId = (window.__phonicsSpeechRunId = (window.__phonicsSpeechRunId || 0) + 1);

    const setHighlight = (stepSpec, active) => {
        if (window.__phonicsSpeechRunId !== runId) return;
        const root = document.getElementById(containerId);
        if (!root) return;
        stepSpec.split(',').forEach((s) => {
            const el = root.querySelector(`[data-speak-step="${s}"]`);
            if (!el) return;
            if (active) {
                el.classList.remove('is-speaking');
                void el.offsetWidth;
                el.classList.add('is-speaking');
            } else {
                el.classList.remove('is-speaking');
            }
        });
    };

    for (let i = 0; i < count; i++) {
        const text = texts[i].trim();
        const stepSpec = steps[i];
        if (!text) continue;
        const utterance = new SpeechSynthesisUtterance(text);
        utterance.rate = rate;
        utterance.pitch = 1.0;
        utterance.onstart = () => setHighlight(stepSpec, true);
        utterance.onend = () => setHighlight(stepSpec, false);
        utterance.onerror = () => setHighlight(stepSpec, false);
        synth.speak(utterance);
    }
}

export function stop_speech() {
    if (typeof window === 'undefined' || !('speechSynthesis' in window)) return;
    window.__phonicsSpeechRunId = (window.__phonicsSpeechRunId || 0) + 1;
    window.speechSynthesis.cancel();
    clearSpeakingHighlights();
}
"#)]
extern "C" {
    pub fn speak_text(text: &str, rate: f32);
    fn speak_sequence(container_id: &str, steps_joined: &str, texts_joined: &str, rate: f32);
    fn stop_speech();
}

#[derive(Clone, Copy, PartialEq)]
enum ViewMode {
    FullSlides,
    Interactive,
}

#[derive(Clone, Copy, PartialEq)]
pub enum GuideSection {
    All,
    Level1,
    Blends,
    Digraphs,
    Ccvcc,
}

#[derive(Clone, Copy)]
struct WordRow {
    cells: &'static [(&'static str, bool)],
    word: &'static str,
}

#[derive(Clone, Copy)]
struct BlendGroup {
    heading: &'static str,
    rows: &'static [WordRow],
}

#[derive(Clone, Copy)]
struct SentenceLine {
    /// Sequence of (text, is_highlighted) segments
    parts: &'static [(&'static str, bool)],
}

#[derive(Clone, Copy)]
enum PageContent {
    Cover {
        level: &'static str,
        subtitle: &'static str,
        tagline: &'static str,
    },
    RimeList {
        lesson: &'static str,
        subtitle: &'static str,
        rimes: &'static [&'static str],
    },
    WordGrid {
        lesson: &'static str,
        subtitle: &'static str,
        groups: &'static [BlendGroup],
    },
    SightWords {
        words: &'static [&'static str],
    },
    ConceptIntro {
        lessons: &'static str,
        title: &'static str,
        subtitle: &'static str,
        remember: &'static str,
        example: &'static str,
        explanation: &'static str,
    },
    Sentences {
        lesson: &'static str,
        subtitle: &'static str,
        lines: &'static [SentenceLine],
    },
}

#[derive(Clone, Copy)]
struct GuidePage {
    section: GuideSection,
    content: PageContent,
}

const PAGES: &[GuidePage] = &[
    // --- LEVEL 1 ---
    GuidePage {
        section: GuideSection::Level1,
        content: PageContent::Cover {
            level: "Reading Lesson Guide (Level 1)",
            subtitle: "CVC Word Families & Short Sentences",
            tagline: "Basic Phonics Lessons to begin Reading",
        },
    },
    GuidePage {
        section: GuideSection::Level1,
        content: PageContent::RimeList {
            lesson: "Lesson 1",
            subtitle: "Short A Word Families",
            rimes: &["at", "am", "ab", "an", "ag", "ad"],
        },
    },
    GuidePage {
        section: GuideSection::Level1,
        content: PageContent::RimeList {
            lesson: "Lesson 3",
            subtitle: "Short I Word Families",
            rimes: &["in", "ig", "ip", "it", "id"],
        },
    },
    GuidePage {
        section: GuideSection::Level1,
        content: PageContent::RimeList {
            lesson: "Lesson 5",
            subtitle: "Short U Word Families",
            rimes: &["ut", "un", "ub", "ug"],
        },
    },
    GuidePage {
        section: GuideSection::Level1,
        content: PageContent::WordGrid {
            lesson: "Lesson 9",
            subtitle: "Word Family",
            groups: &[BlendGroup {
                heading: "-ot",
                rows: &[
                    WordRow { cells: &[("c", false), ("ot", true)], word: "cot" },
                    WordRow { cells: &[("d", false), ("ot", true)], word: "dot" },
                    WordRow { cells: &[("h", false), ("ot", true)], word: "hot" },
                    WordRow { cells: &[("p", false), ("ot", true)], word: "pot" },
                    WordRow { cells: &[("r", false), ("ot", true)], word: "rot" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Level1,
        content: PageContent::WordGrid {
            lesson: "Lesson 11",
            subtitle: "Word Family",
            groups: &[BlendGroup {
                heading: "-ab",
                rows: &[
                    WordRow { cells: &[("c", false), ("ab", true)], word: "cab" },
                    WordRow { cells: &[("d", false), ("ab", true)], word: "dab" },
                    WordRow { cells: &[("j", false), ("ab", true)], word: "jab" },
                    WordRow { cells: &[("n", false), ("ab", true)], word: "nab" },
                    WordRow { cells: &[("t", false), ("ab", true)], word: "tab" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Level1,
        content: PageContent::WordGrid {
            lesson: "Lesson 13",
            subtitle: "Word Family",
            groups: &[BlendGroup {
                heading: "-id",
                rows: &[
                    WordRow { cells: &[("b", false), ("id", true)], word: "bid" },
                    WordRow { cells: &[("h", false), ("id", true)], word: "hid" },
                    WordRow { cells: &[("k", false), ("id", true)], word: "kid" },
                    WordRow { cells: &[("l", false), ("id", true)], word: "lid" },
                    WordRow { cells: &[("r", false), ("id", true)], word: "rid" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Level1,
        content: PageContent::WordGrid {
            lesson: "Lesson 15",
            subtitle: "Word Family",
            groups: &[BlendGroup {
                heading: "-ub",
                rows: &[
                    WordRow { cells: &[("c", false), ("ub", true)], word: "cub" },
                    WordRow { cells: &[("h", false), ("ub", true)], word: "hub" },
                    WordRow { cells: &[("r", false), ("ub", true)], word: "rub" },
                    WordRow { cells: &[("s", false), ("ub", true)], word: "sub" },
                    WordRow { cells: &[("t", false), ("ub", true)], word: "tub" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Level1,
        content: PageContent::WordGrid {
            lesson: "Lesson 17",
            subtitle: "Word Family",
            groups: &[BlendGroup {
                heading: "-en",
                rows: &[
                    WordRow { cells: &[("d", false), ("en", true)], word: "den" },
                    WordRow { cells: &[("h", false), ("en", true)], word: "hen" },
                    WordRow { cells: &[("m", false), ("en", true)], word: "men" },
                    WordRow { cells: &[("p", false), ("en", true)], word: "pen" },
                    WordRow { cells: &[("t", false), ("en", true)], word: "ten" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Level1,
        content: PageContent::WordGrid {
            lesson: "Lesson 19",
            subtitle: "Word Family",
            groups: &[BlendGroup {
                heading: "-on",
                rows: &[
                    WordRow { cells: &[("c", false), ("on", true)], word: "con" },
                    WordRow { cells: &[("h", false), ("on", true)], word: "hon" },
                    WordRow { cells: &[("s", false), ("on", true)], word: "son" },
                    WordRow { cells: &[("t", false), ("on", true)], word: "ton" },
                    WordRow { cells: &[("w", false), ("on", true)], word: "won" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Level1,
        content: PageContent::WordGrid {
            lesson: "Lesson 21",
            subtitle: "Word Family",
            groups: &[BlendGroup {
                heading: "-am",
                rows: &[
                    WordRow { cells: &[("d", false), ("am", true)], word: "dam" },
                    WordRow { cells: &[("h", false), ("am", true)], word: "ham" },
                    WordRow { cells: &[("j", false), ("am", true)], word: "jam" },
                    WordRow { cells: &[("r", false), ("am", true)], word: "ram" },
                    WordRow { cells: &[("y", false), ("am", true)], word: "yam" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Level1,
        content: PageContent::WordGrid {
            lesson: "Lesson 23",
            subtitle: "Word Family",
            groups: &[BlendGroup {
                heading: "-ig",
                rows: &[
                    WordRow { cells: &[("b", false), ("ig", true)], word: "big" },
                    WordRow { cells: &[("d", false), ("ig", true)], word: "dig" },
                    WordRow { cells: &[("f", false), ("ig", true)], word: "fig" },
                    WordRow { cells: &[("p", false), ("ig", true)], word: "pig" },
                    WordRow { cells: &[("w", false), ("ig", true)], word: "wig" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Level1,
        content: PageContent::WordGrid {
            lesson: "Lesson 25",
            subtitle: "Word Family",
            groups: &[BlendGroup {
                heading: "-ug",
                rows: &[
                    WordRow { cells: &[("b", false), ("ug", true)], word: "bug" },
                    WordRow { cells: &[("d", false), ("ug", true)], word: "dug" },
                    WordRow { cells: &[("h", false), ("ug", true)], word: "hug" },
                    WordRow { cells: &[("m", false), ("ug", true)], word: "mug" },
                    WordRow { cells: &[("r", false), ("ug", true)], word: "rug" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Level1,
        content: PageContent::WordGrid {
            lesson: "Lesson 27",
            subtitle: "Word Family",
            groups: &[BlendGroup {
                heading: "-ip",
                rows: &[
                    WordRow { cells: &[("d", false), ("ip", true)], word: "dip" },
                    WordRow { cells: &[("h", false), ("ip", true)], word: "hip" },
                    WordRow { cells: &[("l", false), ("ip", true)], word: "lip" },
                    WordRow { cells: &[("r", false), ("ip", true)], word: "rip" },
                    WordRow { cells: &[("z", false), ("ip", true)], word: "zip" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Level1,
        content: PageContent::WordGrid {
            lesson: "Lesson 29",
            subtitle: "Word Family",
            groups: &[BlendGroup {
                heading: "-ap",
                rows: &[
                    WordRow { cells: &[("c", false), ("ap", true)], word: "cap" },
                    WordRow { cells: &[("l", false), ("ap", true)], word: "lap" },
                    WordRow { cells: &[("m", false), ("ap", true)], word: "map" },
                    WordRow { cells: &[("n", false), ("ap", true)], word: "nap" },
                    WordRow { cells: &[("t", false), ("ap", true)], word: "tap" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Level1,
        content: PageContent::Sentences {
            lesson: "Lesson 31",
            subtitle: "Reading Sentences — Short \"a\"",
            lines: &[
                SentenceLine { parts: &[("The ", false), ("cat", true), (" ", false), ("sat", true), (".", false)] },
                SentenceLine { parts: &[("Sam ", false), ("can", true), (" ", false), ("ram", true), (".", false)] },
                SentenceLine { parts: &[("Dad ", false), ("can", true), (" ", false), ("pat", true), (".", false)] },
            ],
        },
    },
    GuidePage {
        section: GuideSection::Level1,
        content: PageContent::Sentences {
            lesson: "Lesson 33",
            subtitle: "Reading Sentences — Short \"i\"",
            lines: &[
                SentenceLine { parts: &[("The ", false), ("kid", true), (" ", false), ("hid", true), (".", false)] },
                SentenceLine { parts: &[("Dig the ", false), ("fig", true), (".", false)] },
                SentenceLine { parts: &[("Rip the ", false), ("tip", true), (".", false)] },
            ],
        },
    },
    GuidePage {
        section: GuideSection::Level1,
        content: PageContent::Sentences {
            lesson: "Lesson 35",
            subtitle: "Reading Sentences — Short \"u\"",
            lines: &[
                SentenceLine { parts: &[("The ", false), ("gum", true), (" ", false), ("yum", true), (".", false)] },
                SentenceLine { parts: &[("Pup", true), (" ", false), ("run", true), (" ", false), ("up", true), (".", false)] },
                SentenceLine { parts: &[("Cut", true), (" the ", false), ("nut", true), (".", false)] },
            ],
        },
    },
    GuidePage {
        section: GuideSection::Level1,
        content: PageContent::Sentences {
            lesson: "Lesson 39",
            subtitle: "Reading Sentences — \"-ot\"",
            lines: &[
                SentenceLine { parts: &[("The ", false), ("pot", true), (" is ", false), ("hot", true), (".", false)] },
                SentenceLine { parts: &[("Dot", true), (" ", false), ("got", true), (" a ", false), ("lot", true), (".", false)] },
                SentenceLine { parts: &[("The ", false), ("cot", true), (" can ", false), ("rot", true), (".", false)] },
            ],
        },
    },
    GuidePage {
        section: GuideSection::Level1,
        content: PageContent::Sentences {
            lesson: "Lesson 40",
            subtitle: "Reading Sentences — \"-un\"",
            lines: &[
                SentenceLine { parts: &[("The ", false), ("sun", true), (" is ", false), ("fun", true), (".", false)] },
                SentenceLine { parts: &[("Pup got the ", false), ("bun", true), (".", false)] },
                SentenceLine { parts: &[("The bug can ", false), ("run", true), (".", false)] },
            ],
        },
    },

    // --- LEVEL 2: BLENDS, DOUBLE CONSONANTS, DIGRAPHS, CCVCC ---
    GuidePage {
        section: GuideSection::Blends,
        content: PageContent::Cover {
            level: "Reading Lesson Guide (Level 2)",
            subtitle: "CCVC, CVCC, CCVCC",
            tagline: "Consonant Blends, Double Consonants & Digraphs",
        },
    },
    GuidePage {
        section: GuideSection::Blends,
        content: PageContent::SightWords {
            words: &[
                "the", "are", "me",
                "him", "was", "for",
                "his", "yes", "no",
                "her", "see", "as",
                "you", "all", "am",
                "not", "and", "an",
            ],
        },
    },
    // Initial Consonant Blends
    GuidePage {
        section: GuideSection::Blends,
        content: PageContent::WordGrid {
            lesson: "Lesson 1",
            subtitle: "(Initial Consonant Blend)",
            groups: &[BlendGroup {
                heading: "bl",
                rows: &[
                    WordRow { cells: &[("bl", true), ("a", false), ("b", false)], word: "blab" },
                    WordRow { cells: &[("bl", true), ("e", false), ("d", false)], word: "bled" },
                    WordRow { cells: &[("bl", true), ("i", false), ("p", false)], word: "blip" },
                    WordRow { cells: &[("bl", true), ("o", false), ("g", false)], word: "blog" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Blends,
        content: PageContent::WordGrid {
            lesson: "Lesson 3",
            subtitle: "(Initial Consonant Blend)",
            groups: &[BlendGroup {
                heading: "cl",
                rows: &[
                    WordRow { cells: &[("cl", true), ("a", false), ("p", false)], word: "clap" },
                    WordRow { cells: &[("cl", true), ("i", false), ("p", false)], word: "clip" },
                    WordRow { cells: &[("cl", true), ("o", false), ("g", false)], word: "clog" },
                    WordRow { cells: &[("cl", true), ("u", false), ("b", false)], word: "club" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Blends,
        content: PageContent::WordGrid {
            lesson: "Lesson 5",
            subtitle: "(Initial Consonant Blend)",
            groups: &[BlendGroup {
                heading: "dr",
                rows: &[
                    WordRow { cells: &[("dr", true), ("a", false), ("g", false)], word: "drag" },
                    WordRow { cells: &[("dr", true), ("i", false), ("p", false)], word: "drip" },
                    WordRow { cells: &[("dr", true), ("o", false), ("p", false)], word: "drop" },
                    WordRow { cells: &[("dr", true), ("u", false), ("m", false)], word: "drum" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Blends,
        content: PageContent::WordGrid {
            lesson: "Lesson 7",
            subtitle: "(Initial Consonant Blend)",
            groups: &[BlendGroup {
                heading: "fr",
                rows: &[
                    WordRow { cells: &[("fr", true), ("a", false), ("g", false)], word: "frag" },
                    WordRow { cells: &[("fr", true), ("a", false), ("t", false)], word: "frat" },
                    WordRow { cells: &[("fr", true), ("e", false), ("t", false)], word: "fret" },
                    WordRow { cells: &[("fr", true), ("o", false), ("g", false)], word: "frog" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Blends,
        content: PageContent::WordGrid {
            lesson: "Lesson 9",
            subtitle: "(Initial Consonant Blend)",
            groups: &[BlendGroup {
                heading: "gr",
                rows: &[
                    WordRow { cells: &[("gr", true), ("a", false), ("b", false)], word: "grab" },
                    WordRow { cells: &[("gr", true), ("a", false), ("m", false)], word: "gram" },
                    WordRow { cells: &[("gr", true), ("i", false), ("d", false)], word: "grid" },
                    WordRow { cells: &[("gr", true), ("i", false), ("p", false)], word: "grip" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Blends,
        content: PageContent::WordGrid {
            lesson: "Lesson 11",
            subtitle: "(Initial Consonant Blend)",
            groups: &[BlendGroup {
                heading: "pr",
                rows: &[
                    WordRow { cells: &[("pr", true), ("e", false), ("p", false)], word: "prep" },
                    WordRow { cells: &[("pr", true), ("o", false), ("d", false)], word: "prod" },
                    WordRow { cells: &[("pr", true), ("o", false), ("m", false)], word: "prom" },
                    WordRow { cells: &[("pr", true), ("o", false), ("p", false)], word: "prop" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Blends,
        content: PageContent::WordGrid {
            lesson: "Lesson 13",
            subtitle: "(Initial Consonant Blend)",
            groups: &[BlendGroup {
                heading: "sl",
                rows: &[
                    WordRow { cells: &[("sl", true), ("a", false), ("p", false)], word: "slap" },
                    WordRow { cells: &[("sl", true), ("e", false), ("d", false)], word: "sled" },
                    WordRow { cells: &[("sl", true), ("i", false), ("p", false)], word: "slip" },
                    WordRow { cells: &[("sl", true), ("o", false), ("t", false)], word: "slot" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Blends,
        content: PageContent::WordGrid {
            lesson: "Lesson 15",
            subtitle: "(Initial Consonant Blend)",
            groups: &[BlendGroup {
                heading: "sp",
                rows: &[
                    WordRow { cells: &[("sp", true), ("a", false), ("n", false)], word: "span" },
                    WordRow { cells: &[("sp", true), ("e", false), ("d", false)], word: "sped" },
                    WordRow { cells: &[("sp", true), ("i", false), ("n", false)], word: "spin" },
                    WordRow { cells: &[("sp", true), ("o", false), ("t", false)], word: "spot" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Blends,
        content: PageContent::WordGrid {
            lesson: "Lesson 17",
            subtitle: "(Initial Consonant Blend)",
            groups: &[BlendGroup {
                heading: "sw",
                rows: &[
                    WordRow { cells: &[("sw", true), ("a", false), ("b", false)], word: "swab" },
                    WordRow { cells: &[("sw", true), ("a", false), ("n", false)], word: "swan" },
                    WordRow { cells: &[("sw", true), ("a", false), ("p", false)], word: "swap" },
                    WordRow { cells: &[("sw", true), ("i", false), ("m", false)], word: "swim" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Blends,
        content: PageContent::WordGrid {
            lesson: "Lesson 19",
            subtitle: "(Initial Consonant Blend)",
            groups: &[BlendGroup {
                heading: "tw",
                rows: &[
                    WordRow { cells: &[("tw", true), ("i", false), ("g", false)], word: "twig" },
                    WordRow { cells: &[("tw", true), ("i", false), ("n", false)], word: "twin" },
                    WordRow { cells: &[("tw", true), ("i", false), ("t", false)], word: "twit" },
                ],
            }],
        },
    },
    // Final Consonant Blends
    GuidePage {
        section: GuideSection::Blends,
        content: PageContent::WordGrid {
            lesson: "Lesson 21",
            subtitle: "(Final Consonant Blend)",
            groups: &[BlendGroup {
                heading: "ct",
                rows: &[
                    WordRow { cells: &[("f", false), ("a", false), ("ct", true)], word: "fact" },
                    WordRow { cells: &[("p", false), ("a", false), ("ct", true)], word: "pact" },
                    WordRow { cells: &[("t", false), ("a", false), ("ct", true)], word: "tact" },
                    WordRow { cells: &[("d", false), ("u", false), ("ct", true)], word: "duct" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Blends,
        content: PageContent::WordGrid {
            lesson: "Lesson 22",
            subtitle: "(Final Consonant Blend)",
            groups: &[
                BlendGroup {
                    heading: "lk",
                    rows: &[
                        WordRow { cells: &[("m", false), ("i", false), ("lk", true)], word: "milk" },
                        WordRow { cells: &[("s", false), ("i", false), ("lk", true)], word: "silk" },
                    ],
                },
                BlendGroup {
                    heading: "lp",
                    rows: &[
                        WordRow { cells: &[("h", false), ("e", false), ("lp", true)], word: "help" },
                        WordRow { cells: &[("p", false), ("u", false), ("lp", true)], word: "pulp" },
                    ],
                },
            ],
        },
    },
    GuidePage {
        section: GuideSection::Blends,
        content: PageContent::WordGrid {
            lesson: "Lesson 24",
            subtitle: "(Final Consonant Blend)",
            groups: &[BlendGroup {
                heading: "mp",
                rows: &[
                    WordRow { cells: &[("c", false), ("a", false), ("mp", true)], word: "camp" },
                    WordRow { cells: &[("l", false), ("a", false), ("mp", true)], word: "lamp" },
                    WordRow { cells: &[("b", false), ("u", false), ("mp", true)], word: "bump" },
                    WordRow { cells: &[("j", false), ("u", false), ("mp", true)], word: "jump" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Blends,
        content: PageContent::WordGrid {
            lesson: "Lesson 26",
            subtitle: "(Final Consonant Blend)",
            groups: &[BlendGroup {
                heading: "ng",
                rows: &[
                    WordRow { cells: &[("h", false), ("a", false), ("ng", true)], word: "hang" },
                    WordRow { cells: &[("k", false), ("i", false), ("ng", true)], word: "king" },
                    WordRow { cells: &[("s", false), ("o", false), ("ng", true)], word: "song" },
                    WordRow { cells: &[("l", false), ("u", false), ("ng", true)], word: "lung" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Blends,
        content: PageContent::WordGrid {
            lesson: "Lesson 28",
            subtitle: "(Final Consonant Blend)",
            groups: &[BlendGroup {
                heading: "nt",
                rows: &[
                    WordRow { cells: &[("b", false), ("e", false), ("nt", true)], word: "bent" },
                    WordRow { cells: &[("m", false), ("i", false), ("nt", true)], word: "mint" },
                    WordRow { cells: &[("f", false), ("o", false), ("nt", true)], word: "font" },
                    WordRow { cells: &[("h", false), ("u", false), ("nt", true)], word: "hunt" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Blends,
        content: PageContent::WordGrid {
            lesson: "Lesson 30",
            subtitle: "(Final Consonant Blend)",
            groups: &[BlendGroup {
                heading: "st",
                rows: &[
                    WordRow { cells: &[("f", false), ("a", false), ("st", true)], word: "fast" },
                    WordRow { cells: &[("n", false), ("e", false), ("st", true)], word: "nest" },
                    WordRow { cells: &[("m", false), ("i", false), ("st", true)], word: "mist" },
                    WordRow { cells: &[("l", false), ("o", false), ("st", true)], word: "lost" },
                ],
            }],
        },
    },
    // Double Consonants
    GuidePage {
        section: GuideSection::Blends,
        content: PageContent::WordGrid {
            lesson: "Lesson 31",
            subtitle: "(Double Consonant)",
            groups: &[BlendGroup {
                heading: "ff",
                rows: &[
                    WordRow { cells: &[("b", false), ("u", false), ("ff", true)], word: "buff" },
                    WordRow { cells: &[("c", false), ("u", false), ("ff", true)], word: "cuff" },
                    WordRow { cells: &[("h", false), ("u", false), ("ff", true)], word: "huff" },
                    WordRow { cells: &[("p", false), ("u", false), ("ff", true)], word: "puff" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Blends,
        content: PageContent::WordGrid {
            lesson: "Lesson 33",
            subtitle: "(Double Consonant)",
            groups: &[BlendGroup {
                heading: "ss",
                rows: &[
                    WordRow { cells: &[("b", false), ("a", false), ("ss", true)], word: "bass" },
                    WordRow { cells: &[("m", false), ("e", false), ("ss", true)], word: "mess" },
                    WordRow { cells: &[("k", false), ("i", false), ("ss", true)], word: "kiss" },
                    WordRow { cells: &[("b", false), ("o", false), ("ss", true)], word: "boss" },
                ],
            }],
        },
    },

    // --- DIGRAPHS ---
    GuidePage {
        section: GuideSection::Digraphs,
        content: PageContent::ConceptIntro {
            lessons: "Lessons 35 – 42",
            title: "Digraph",
            subtitle: "Two letters working together to make one sound",
            remember: "Remember: A digraph is when two letters work together to make one sound.",
            example: "(e.g., ship)",
            explanation: "The sounds /s/ and /h/ work together to make the /sh/ sound. Then we add /i/ and /p/ to read the word.",
        },
    },
    GuidePage {
        section: GuideSection::Digraphs,
        content: PageContent::WordGrid {
            lesson: "Lesson 36",
            subtitle: "(Initial Consonant Digraph — silent 'k')",
            groups: &[BlendGroup {
                heading: "kn",
                rows: &[
                    WordRow { cells: &[("kn", true), ("i", false), ("t", false)], word: "knit" },
                    WordRow { cells: &[("kn", true), ("o", false), ("b", false)], word: "knob" },
                    WordRow { cells: &[("kn", true), ("o", false), ("t", false)], word: "knot" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Digraphs,
        content: PageContent::WordGrid {
            lesson: "Lesson 38",
            subtitle: "(Final Consonant Digraph)",
            groups: &[BlendGroup {
                heading: "sh",
                rows: &[
                    WordRow { cells: &[("c", false), ("a", false), ("sh", true)], word: "cash" },
                    WordRow { cells: &[("m", false), ("e", false), ("sh", true)], word: "mesh" },
                    WordRow { cells: &[("f", false), ("i", false), ("sh", true)], word: "fish" },
                    WordRow { cells: &[("w", false), ("i", false), ("sh", true)], word: "wish" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Digraphs,
        content: PageContent::WordGrid {
            lesson: "Lesson 41",
            subtitle: "(Initial / Final Consonant Digraph)",
            groups: &[BlendGroup {
                heading: "th",
                rows: &[
                    WordRow { cells: &[("th", true), ("i", false), ("n", false)], word: "thin" },
                    WordRow { cells: &[("b", false), ("a", false), ("th", true)], word: "bath" },
                    WordRow { cells: &[("m", false), ("a", false), ("th", true)], word: "math" },
                    WordRow { cells: &[("p", false), ("a", false), ("th", true)], word: "path" },
                ],
            }],
        },
    },

    // --- CCVCC & READING EXERCISES ---
    GuidePage {
        section: GuideSection::Ccvcc,
        content: PageContent::ConceptIntro {
            lessons: "Lessons 43 – 47",
            title: "CCVCC",
            subtitle: "(Consonant-Consonant-Vowel-Consonant-Consonant)",
            remember: "Remember: These words have 5 letters. Start with the blend, add the vowel, then finish with the ending sounds.",
            example: "(e.g., plant)",
            explanation: "Start with the blend /pl/, then say the vowel /a/, and finish with /nt/. Now blend the sounds together to read the word \"plant\".",
        },
    },
    GuidePage {
        section: GuideSection::Ccvcc,
        content: PageContent::WordGrid {
            lesson: "Lesson 44",
            subtitle: "(Short E /e/)",
            groups: &[BlendGroup {
                heading: "/e/",
                rows: &[
                    WordRow { cells: &[("bl", false), ("e", true), ("nd", false)], word: "blend" },
                    WordRow { cells: &[("ch", false), ("e", true), ("ck", false)], word: "check" },
                    WordRow { cells: &[("dr", false), ("e", true), ("ss", false)], word: "dress" },
                    WordRow { cells: &[("fr", false), ("e", true), ("sh", false)], word: "fresh" },
                    WordRow { cells: &[("sm", false), ("e", true), ("ll", false)], word: "smell" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Ccvcc,
        content: PageContent::WordGrid {
            lesson: "Lesson 46",
            subtitle: "(Short O /o/)",
            groups: &[BlendGroup {
                heading: "/o/",
                rows: &[
                    WordRow { cells: &[("bl", false), ("o", true), ("nd", false)], word: "blond" },
                    WordRow { cells: &[("cl", false), ("o", true), ("ck", false)], word: "clock" },
                    WordRow { cells: &[("cr", false), ("o", true), ("ss", false)], word: "cross" },
                    WordRow { cells: &[("fr", false), ("o", true), ("st", false)], word: "frost" },
                    WordRow { cells: &[("st", false), ("o", true), ("mp", false)], word: "stomp" },
                ],
            }],
        },
    },
    GuidePage {
        section: GuideSection::Ccvcc,
        content: PageContent::Sentences {
            lesson: "Lesson 48",
            subtitle: "(Reading Exercise) — CCVC",
            lines: &[
                SentenceLine { parts: &[("I hit a ", false), ("drum", true), (".", false)] },
                SentenceLine { parts: &[("I ", false), ("grab", true), (" a toy.", false)] },
                SentenceLine { parts: &[("The ", false), ("flag", true), (" is red.", false)] },
                SentenceLine { parts: &[("He got a ", false), ("plan", true), (".", false)] },
                SentenceLine { parts: &[("She went on a ", false), ("trip", true), (".", false)] },
            ],
        },
    },
    GuidePage {
        section: GuideSection::Ccvcc,
        content: PageContent::Sentences {
            lesson: "Lesson 50",
            subtitle: "(Reading Exercise) — CCVCC",
            lines: &[
                SentenceLine { parts: &[("She is ", false), ("blond", true), (".", false)] },
                SentenceLine { parts: &[("We ", false), ("stand", true), (" up.", false)] },
                SentenceLine { parts: &[("He ", false), ("slept", true), (" well.", false)] },
                SentenceLine { parts: &[("I see a ", false), ("truck", true), (".", false)] },
                SentenceLine { parts: &[("The ", false), ("clock", true), (" is big.", false)] },
            ],
        },
    },
];

#[component]
pub fn ReadingGuide() -> Element {
    let mut section = use_signal(|| GuideSection::All);
    let mut view_mode = use_signal(|| ViewMode::FullSlides);

    let filters = [
        (GuideSection::All, "All Pages"),
        (GuideSection::Level1, "Level 1 (CVC)"),
        (GuideSection::Blends, "Consonant Blends"),
        (GuideSection::Digraphs, "Digraphs"),
        (GuideSection::Ccvcc, "CCVCC & Reading"),
    ];

    let visible_pages: Vec<(usize, &GuidePage)> = PAGES
        .iter()
        .enumerate()
        .filter(|(_, p)| *section.read() == GuideSection::All || p.section == *section.read())
        .collect();

    let total = visible_pages.len();
    let is_interactive = *view_mode.read() == ViewMode::Interactive;

    rsx! {
        div { class: "guide-container",
            // Two-mode toggle: Full Slides (default) vs Interactive + Speech
            div { class: "guide-view-toggle",
                button {
                    class: if !is_interactive { "guide-view-btn active" } else { "guide-view-btn" },
                    onclick: move |_| {
                        stop_speech();
                        view_mode.set(ViewMode::FullSlides);
                    },
                    "📖 Full Slides"
                }
                button {
                    class: if is_interactive { "guide-view-btn active" } else { "guide-view-btn" },
                    onclick: move |_| {
                        stop_speech();
                        view_mode.set(ViewMode::Interactive);
                    },
                    "🔊 Interactive"
                }
            }

            // Section filter pills
            div { class: "guide-filters",
                for (sec, label_text) in filters {
                    button {
                        class: if *section.read() == sec { "guide-filter-btn active" } else { "guide-filter-btn" },
                        onclick: move |_| {
                            stop_speech();
                            section.set(sec);
                        },
                        "{label_text}"
                    }
                }
            }

            p { class: "guide-count",
                if is_interactive {
                    "Tap any word or press Speak across {total} interactive lessons"
                } else {
                    "Scroll through {total} pages"
                }
            }

            // Scrollable pages stack
            div { class: "guide-pages",
                for (idx, (orig_idx, page)) in visible_pages.iter().enumerate() {
                    {
                        let page_num = idx + 1;
                        let orig_idx = *orig_idx;
                        if is_interactive {
                            rsx! {
                                InteractivePageCard {
                                    key: "interactive-{orig_idx}",
                                    page_idx: orig_idx,
                                    page_num: page_num,
                                    total: total,
                                }
                            }
                        } else {
                            rsx! {
                                article { class: "guide-page", key: "slide-{orig_idx}",
                                    span { class: "guide-page-num", "Page {page_num} / {total}" }
                                    {render_page_content(page.content)}
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn sentence_plain_text(line: &SentenceLine) -> String {
    let mut s = String::new();
    for (part, _) in line.parts {
        s.push_str(part);
    }
    s
}

fn speak_word_row(container_id: &str, row: &WordRow) {
    let mut steps: Vec<String> = (0..row.cells.len()).map(|i| i.to_string()).collect();
    steps.push("arrow,word".to_string());
    let mut texts: Vec<&str> = row.cells.iter().map(|(t, _)| *t).collect();
    texts.push(row.word);
    speak_sequence(container_id, &steps.join("||"), &texts.join("||"), 0.82);
}

fn speak_indexed_list(container_id: &str, items: &[&str], rate: f32) {
    let steps: Vec<String> = (0..items.len()).map(|i| i.to_string()).collect();
    speak_sequence(container_id, &steps.join("||"), &items.join("||"), rate);
}

#[component]
fn InteractivePageCard(page_idx: usize, page_num: usize, total: usize) -> Element {
    let page = &PAGES[page_idx];
    let mut active_idx = use_signal(|| 0usize);
    let card_id = format!("card-{page_idx}");

    rsx! {
        article { id: "{card_id}", class: "guide-page guide-page-interactive",
            span { class: "guide-page-num", "Page {page_num} / {total}" }
            match page.content {
                PageContent::Cover { level, subtitle, tagline } => {
                    let spoken = format!("{level}. {subtitle}. {tagline}");
                    let cid = card_id.clone();
                    rsx! {
                        div { class: "guide-cover", "data-speak-step": "0",
                            div { class: "guide-cover-badge", "Interactive Lesson Guide" }
                            h2 { class: "guide-cover-title", "{level}" }
                            p { class: "guide-cover-subtitle", "{subtitle}" }
                            p { class: "guide-cover-tagline", "{tagline}" }
                        }
                        div { class: "tts-controls",
                            button {
                                class: "tts-btn tts-speak",
                                onclick: move |_| {
                                    speak_sequence(&cid, "0", &spoken, 0.92);
                                },
                                "🔊 Speak"
                            }
                            button {
                                class: "tts-btn tts-stop",
                                onclick: move |_| stop_speech(),
                                "⏹ Stop"
                            }
                        }
                    }
                }
                PageContent::RimeList { lesson, subtitle, rimes } => {
                    let cid_all = card_id.clone();
                    rsx! {
                        div { class: "guide-lesson-header",
                            span { class: "guide-lesson-badge", "{lesson}" }
                            p { class: "guide-lesson-subtitle", "{subtitle}" }
                        }
                        p { class: "interactive-hint", "Tap a sound or press Read All" }
                        div { class: "guide-rime-grid",
                            for (i, rime) in rimes.iter().enumerate() {
                                {
                                    let rime_str = *rime;
                                    let cid = card_id.clone();
                                    let step = i.to_string();
                                    rsx! {
                                        button {
                                            key: "rime-{i}",
                                            "data-speak-step": "{step}",
                                            class: "guide-rime-pill interactive-tile",
                                            onclick: move |_| {
                                                speak_sequence(&cid, &step, rime_str, 0.82);
                                            },
                                            "{rime_str}"
                                        }
                                    }
                                }
                            }
                        }
                        div { class: "tts-controls",
                            button {
                                class: "tts-btn tts-speak",
                                onclick: move |_| {
                                    speak_indexed_list(&cid_all, rimes, 0.8);
                                },
                                "🔊 Read All"
                            }
                            button {
                                class: "tts-btn tts-stop",
                                onclick: move |_| stop_speech(),
                                "⏹ Stop"
                            }
                        }
                    }
                }
                PageContent::WordGrid { lesson, subtitle, groups } => {
                    let flat: Vec<(&'static str, WordRow)> = groups
                        .iter()
                        .flat_map(|g| g.rows.iter().map(move |r| (g.heading, *r)))
                        .collect();
                    let count = flat.len();
                    let idx = (*active_idx.read()).min(count.saturating_sub(1));
                    let (heading, row) = flat[idx];
                    let prev_idx = if idx == 0 { count.saturating_sub(1) } else { idx - 1 };
                    let prev_row = flat[prev_idx].1;
                    let next_idx = (idx + 1) % count;
                    let next_row = flat[next_idx].1;
                    let cid_prev = card_id.clone();
                    let cid_speak = card_id.clone();
                    let cid_next = card_id.clone();
                    let cid_word = card_id.clone();

                    rsx! {
                        div { class: "guide-lesson-header",
                            span { class: "guide-lesson-badge", "{lesson}" }
                            p { class: "guide-lesson-subtitle", "{subtitle}" }
                        }

                        h3 { class: "guide-blend-heading", "{heading}" }

                        // Audio-synced single-word blending stage
                        div {
                            class: "interactive-stage",
                            key: "stage-{idx}",
                            div { class: "guide-cells interactive-cells",
                                for (ci, (text, is_hl)) in row.cells.iter().enumerate() {
                                    {
                                        let cell_text = *text;
                                        let cid = card_id.clone();
                                        let step = ci.to_string();
                                        let base = if *is_hl { "guide-cell highlight interactive-cell" } else { "guide-cell interactive-cell" };
                                        rsx! {
                                            button {
                                                "data-speak-step": "{step}",
                                                class: "{base}",
                                                onclick: move |_| {
                                                    speak_sequence(&cid, &step, cell_text, 0.8);
                                                },
                                                "{cell_text}"
                                            }
                                        }
                                    }
                                }
                            }
                            span { class: "guide-arrow", "data-speak-step": "arrow", "→" }
                            button {
                                "data-speak-step": "word",
                                class: "guide-result-word interactive-result",
                                onclick: move |_| {
                                    speak_sequence(&cid_word, "arrow,word", row.word, 0.85);
                                },
                                "{row.word}"
                            }
                        }

                        // Stepper & Speech buttons
                        div { class: "tts-controls",
                            button {
                                class: "tts-btn tts-nav",
                                onclick: move |_| {
                                    active_idx.set(prev_idx);
                                    speak_word_row(&cid_prev, &prev_row);
                                },
                                "← Prev"
                            }
                            button {
                                class: "tts-btn tts-speak",
                                onclick: move |_| {
                                    speak_word_row(&cid_speak, &row);
                                },
                                "🔊 Blend & Speak"
                            }
                            button {
                                class: "tts-btn tts-stop",
                                onclick: move |_| stop_speech(),
                                "⏹ Stop"
                            }
                            button {
                                class: "tts-btn tts-nav",
                                onclick: move |_| {
                                    active_idx.set(next_idx);
                                    speak_word_row(&cid_next, &next_row);
                                },
                                "Next →"
                            }
                        }

                        // Quick word pills for this lesson
                        div { class: "interactive-word-pills",
                            for (wi, (_, wrow)) in flat.iter().enumerate() {
                                {
                                    let w = wrow.word;
                                    let pill_row = *wrow;
                                    let cid = card_id.clone();
                                    rsx! {
                                        button {
                                            class: if wi == idx { "word-pill active" } else { "word-pill" },
                                            onclick: move |_| {
                                                active_idx.set(wi);
                                                speak_word_row(&cid, &pill_row);
                                            },
                                            "{w}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                PageContent::SightWords { words } => {
                    let cid_all = card_id.clone();
                    rsx! {
                        div { class: "guide-lesson-header",
                            span { class: "guide-lesson-badge", "Sight Words" }
                            p { class: "guide-lesson-subtitle", "Tap any word or press Read All" }
                        }
                        div { class: "guide-sight-grid",
                            for (i, word) in words.iter().enumerate() {
                                {
                                    let w = *word;
                                    let cid = card_id.clone();
                                    let step = i.to_string();
                                    rsx! {
                                        button {
                                            key: "sight-{i}",
                                            "data-speak-step": "{step}",
                                            class: "guide-sight-word interactive-tile",
                                            onclick: move |_| {
                                                speak_sequence(&cid, &step, w, 0.85);
                                            },
                                            "{w}"
                                        }
                                    }
                                }
                            }
                        }
                        div { class: "tts-controls",
                            button {
                                class: "tts-btn tts-speak",
                                onclick: move |_| {
                                    speak_indexed_list(&cid_all, words, 0.8);
                                },
                                "🔊 Read All"
                            }
                            button {
                                class: "tts-btn tts-stop",
                                onclick: move |_| stop_speech(),
                                "⏹ Stop"
                            }
                        }
                    }
                }
                PageContent::ConceptIntro {
                    lessons,
                    title,
                    subtitle,
                    remember,
                    example,
                    explanation,
                } => {
                    let spoken = format!("{title}. {remember} {explanation}");
                    let cid = card_id.clone();
                    rsx! {
                        div { class: "guide-concept", "data-speak-step": "0",
                            p { class: "guide-concept-lessons", "{lessons}" }
                            h2 { class: "guide-concept-title", "{title}" }
                            p { class: "guide-concept-subtitle", "{subtitle}" }
                            div { class: "guide-concept-box",
                                p { class: "guide-concept-remember", "{remember}" }
                                p { class: "guide-concept-example", "{example}" }
                                p { class: "guide-concept-explanation", "{explanation}" }
                            }
                        }
                        div { class: "tts-controls",
                            button {
                                class: "tts-btn tts-speak",
                                onclick: move |_| {
                                    speak_sequence(&cid, "0", &spoken, 0.92);
                                },
                                "🔊 Read Aloud"
                            }
                            button {
                                class: "tts-btn tts-stop",
                                onclick: move |_| stop_speech(),
                                "⏹ Stop"
                            }
                        }
                    }
                }
                PageContent::Sentences { lesson, subtitle, lines } => {
                    let cid_all = card_id.clone();
                    let all_plains: Vec<String> = lines.iter().map(sentence_plain_text).collect();
                    rsx! {
                        div { class: "guide-lesson-header",
                            span { class: "guide-lesson-badge", "{lesson}" }
                            p { class: "guide-lesson-subtitle", "{subtitle}" }
                        }
                        p { class: "interactive-hint", "Tap any sentence or press Read All" }
                        div { class: "guide-sentences",
                            for (i, line) in lines.iter().enumerate() {
                                {
                                    let plain = sentence_plain_text(line);
                                    let cid = card_id.clone();
                                    let step = i.to_string();
                                    rsx! {
                                        button {
                                            key: "sent-{i}",
                                            "data-speak-step": "{step}",
                                            class: "guide-sentence interactive-sentence",
                                            onclick: move |_| {
                                                speak_sequence(&cid, &step, &plain, 0.85);
                                            },
                                            span { class: "sentence-speaker", "🔊" }
                                            span {
                                                for (text, is_hl) in line.parts {
                                                    if *is_hl {
                                                        span { class: "guide-hl", "{text}" }
                                                    } else {
                                                        span { "{text}" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        div { class: "tts-controls",
                            button {
                                class: "tts-btn tts-speak",
                                onclick: move |_| {
                                    let steps: Vec<String> = (0..all_plains.len()).map(|i| i.to_string()).collect();
                                    speak_sequence(&cid_all, &steps.join("||"), &all_plains.join("||"), 0.85);
                                },
                                "🔊 Read All"
                            }
                            button {
                                class: "tts-btn tts-stop",
                                onclick: move |_| stop_speech(),
                                "⏹ Stop"
                            }
                        }
                    }
                }
            }
        }
    }
}

fn render_page_content(content: PageContent) -> Element {
    match content {
        PageContent::Cover { level, subtitle, tagline } => rsx! {
            div { class: "guide-cover",
                div { class: "guide-cover-badge", "Reading Guide" }
                h2 { class: "guide-cover-title", "{level}" }
                p { class: "guide-cover-subtitle", "{subtitle}" }
                p { class: "guide-cover-tagline", "{tagline}" }
            }
        },
        PageContent::RimeList { lesson, subtitle, rimes } => rsx! {
            div { class: "guide-lesson-header",
                span { class: "guide-lesson-badge", "{lesson}" }
                p { class: "guide-lesson-subtitle", "{subtitle}" }
            }
            div { class: "guide-rime-grid",
                for rime in rimes {
                    div { class: "guide-rime-pill", "{rime}" }
                }
            }
        },
        PageContent::WordGrid { lesson, subtitle, groups } => rsx! {
            div { class: "guide-lesson-header",
                span { class: "guide-lesson-badge", "{lesson}" }
                p { class: "guide-lesson-subtitle", "{subtitle}" }
            }
            div { class: "guide-blend-groups",
                for group in groups {
                    div { class: "guide-blend-group",
                        h3 { class: "guide-blend-heading", "{group.heading}" }
                        div { class: "guide-word-rows",
                            for row in group.rows {
                                div { class: "guide-word-row",
                                    div { class: "guide-cells",
                                        for (text, is_hl) in row.cells {
                                            div {
                                                class: if *is_hl { "guide-cell highlight" } else { "guide-cell" },
                                                "{text}"
                                            }
                                        }
                                    }
                                    span { class: "guide-arrow", "→" }
                                    span { class: "guide-result-word", "{row.word}" }
                                }
                            }
                        }
                    }
                }
            }
        },
        PageContent::SightWords { words } => rsx! {
            div { class: "guide-lesson-header",
                span { class: "guide-lesson-badge", "Sight Words" }
                p { class: "guide-lesson-subtitle", "Level 2 High-Frequency Words" }
            }
            div { class: "guide-sight-grid",
                for word in words {
                    div { class: "guide-sight-word", "{word}" }
                }
            }
        },
        PageContent::ConceptIntro {
            lessons,
            title,
            subtitle,
            remember,
            example,
            explanation,
        } => rsx! {
            div { class: "guide-concept",
                p { class: "guide-concept-lessons", "{lessons}" }
                h2 { class: "guide-concept-title", "{title}" }
                p { class: "guide-concept-subtitle", "{subtitle}" }
                div { class: "guide-concept-box",
                    p { class: "guide-concept-remember", "{remember}" }
                    p { class: "guide-concept-example", "{example}" }
                    p { class: "guide-concept-explanation", "{explanation}" }
                }
            }
        },
        PageContent::Sentences { lesson, subtitle, lines } => rsx! {
            div { class: "guide-lesson-header",
                span { class: "guide-lesson-badge", "{lesson}" }
                p { class: "guide-lesson-subtitle", "{subtitle}" }
            }
            div { class: "guide-sentences",
                for line in lines {
                    p { class: "guide-sentence",
                        for (text, is_hl) in line.parts {
                            if *is_hl {
                                span { class: "guide-hl", "{text}" }
                            } else {
                                span { "{text}" }
                            }
                        }
                    }
                }
            }
        },
    }
}
