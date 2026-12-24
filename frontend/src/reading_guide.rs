use dioxus::prelude::*;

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

    rsx! {
        div { class: "guide-container",
            // Section filter pills
            div { class: "guide-filters",
                for (sec, label_text) in filters {
                    button {
                        class: if *section.read() == sec { "guide-filter-btn active" } else { "guide-filter-btn" },
                        onclick: move |_| section.set(sec),
                        "{label_text}"
                    }
                }
            }

            p { class: "guide-count", "Scroll through {total} pages" }

            // Scrollable pages stack
            div { class: "guide-pages",
                for (idx, (_, page)) in visible_pages.iter().enumerate() {
                    {
                        let page_num = idx + 1;
                        rsx! {
                            article { class: "guide-page", key: "{page_num}",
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
