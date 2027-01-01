//! Finds purchases by what people typed about them: the name first, then the product link.
//!
//! Every word of a query must match, in any order. An item is as good as its worst word.

/// How well an item matches, best first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// A whole word.
    Exact,
    /// Part of a word. One or two letters only count at the start of it.
    Contains,
    /// One letter is swapped, added, missing or replaced, in a word of four letters or more.
    Close,
}

impl Level {
    pub const ALL: [Self; 3] = [Self::Exact, Self::Contains, Self::Close];
}

/// Found items sort by this: better levels first, and in each level names before links.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Match {
    pub level: Level,
    /// The name alone does not match.
    pub by_link: bool,
}

/// Characters, without capitals and accents.
type Word = Vec<char>;

/// The searchable words of one item. A new kind of text becomes another field here.
pub struct Entry {
    name: Vec<Word>,
    link: Vec<Word>,
}

impl Entry {
    pub fn new(name: &str, link: &str) -> Self {
        Self {
            name: words(name),
            link: link_words(link),
        }
    }

    fn find_word(&self, word: &Word) -> Option<Match> {
        let by_name = |level| Match {
            level,
            by_link: false,
        };
        // The link only counts for words that the name does not have.
        find_in(&self.name, word, is_part)
            .map(by_name)
            .or_else(|| self.find_in_link(word))
            .or_else(|| {
                let close = self.name.iter().any(|w| is_close(word, w));
                close.then_some(by_name(Level::Close))
            })
    }

    fn find_in_link(&self, word: &Word) -> Option<Match> {
        find_in(&self.link, word, is_link_part).map(|level| Match {
            level,
            by_link: true,
        })
    }
}

/// What to search for. Without any letter or digit there is nothing to search.
pub struct Query {
    words: Vec<Word>,
    /// The same text read as a link or a part of one, such as "example.com". Empty if it is none.
    link: Vec<Word>,
}

impl Query {
    pub fn new(text: &str) -> Option<Self> {
        let text = text.trim();
        let is_link = text.contains('.') && !text.contains(char::is_whitespace);
        let query = Self {
            words: words(text),
            link: link_words(if is_link { text } else { "" }),
        };
        (!query.words.is_empty()).then_some(query)
    }

    pub fn find(&self, entry: &Entry) -> Option<Match> {
        find_all(&self.words, |word| entry.find_word(word))
            .or_else(|| find_all(&self.link, |word| entry.find_in_link(word)))
    }
}

/// The match of the worst word, if there are words and all of them match.
fn find_all(words: &[Word], find: impl Fn(&Word) -> Option<Match>) -> Option<Match> {
    let (first, rest) = words.split_first()?;
    rest.iter().try_fold(find(first)?, |worst, word| {
        let found = find(word)?;
        Some(Match {
            level: worst.level.max(found.level),
            by_link: worst.by_link || found.by_link,
        })
    })
}

fn find_in(words: &[Word], word: &Word, is_part: fn(&Word, &Word) -> bool) -> Option<Level> {
    if words.contains(word) {
        Some(Level::Exact)
    } else if words.iter().any(|w| is_part(word, w)) {
        Some(Level::Contains)
    } else {
        None
    }
}

fn is_part(part: &Word, word: &Word) -> bool {
    word.starts_with(part) || part.len() > 2 && word.windows(part.len()).any(|w| w == part)
}

/// Like [`is_part`], without chance hits: one or two letters are in nearly every link, and words
/// with digits are mostly product numbers, which only match from their start.
fn is_link_part(part: &Word, word: &Word) -> bool {
    part.len() > 2
        && (word.starts_with(part) || !word.iter().any(|c| c.is_numeric()) && is_part(part, word))
}

/// Whether one change turns `typed` into `word` or the start of it.
fn is_close(typed: &Word, word: &Word) -> bool {
    if typed.len() < 4 {
        return false;
    }
    let short = typed.len() == 4;
    let same = typed.iter().zip(word).take_while(|(a, b)| a == b).count();
    let (typed, word) = (&typed[same..], &word[same..]);
    match (typed, word) {
        // One letter too many at the end.
        ([_], []) => true,
        // A different last letter. Longer words would only share their start, as in "lamp" and
        // "laminate".
        ([_], [_]) => true,
        ([_], _) => word[1..].starts_with(typed),
        ([a, b, rest @ ..], [c, d, end @ ..]) if a == d && b == c && end.starts_with(rest) => true,
        ([_, rest @ ..], [_, end @ ..]) => {
            // Three letters are too few to find longer words by, as in "lamp" and "laptop".
            let added = word == rest || !short && word.starts_with(rest);
            added || end.starts_with(rest) || end.starts_with(typed)
        }
        _ => false,
    }
}

/// The words of a text: whatever is between characters that are not letters or digits.
fn words(text: &str) -> Vec<Word> {
    let mut words = vec![Word::new()];
    for c in text.chars().flat_map(char::to_lowercase) {
        let word = words.last_mut().expect("there is always a word");
        match c {
            // Accents that are characters of their own.
            '\u{300}'..='\u{36f}' => {}
            _ if c.is_alphanumeric() => match without_accent(c) {
                "" => word.push(c),
                plain => word.extend(plain.chars()),
            },
            _ if !word.is_empty() => words.push(Word::new()),
            _ => {}
        }
    }
    words.retain(|word| !word.is_empty());
    words
}

/// The words that tell links apart: those of the host and the path, without the ending of the
/// host and other parts that nearly every link has.
fn link_words(link: &str) -> Vec<Word> {
    const COMMON: [&str; 9] = [
        "www", "com", "co", "net", "org", "html", "htm", "php", "index",
    ];
    let link = link.split_once("://").map_or(link, |(_, rest)| rest);
    let link = link.split(['?', '#']).next().unwrap_or_default();
    let (host, path) = link.split_once('/').unwrap_or((link, ""));
    let host = host.rsplit_once('.').map_or(host, |(name, _)| name);
    // "%20" and the like stand for a character that is not a plain letter.
    let mut pieces = path.split('%');
    let mut text = format!("{host} {}", pieces.next().unwrap_or_default());
    for piece in pieces {
        text.push(' ');
        text.push_str(piece.get(2..).unwrap_or_default());
    }
    let mut words = words(&text);
    words.retain(|w| w.len() > 1 && !COMMON.iter().any(|c| c.chars().eq(w.iter().copied())));
    words
}

/// A lower-case Latin letter without its accent, or "" for any other character.
fn without_accent(c: char) -> &'static str {
    match c {
        'à'..='å' | 'ā' | 'ă' | 'ą' | 'ǎ' => "a",
        'æ' => "ae",
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => "c",
        'ď' | 'đ' | 'ð' => "d",
        'è'..='ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => "e",
        'ĝ' | 'ğ' | 'ġ' | 'ģ' => "g",
        'ĥ' | 'ħ' => "h",
        'ì'..='ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => "i",
        'ĵ' => "j",
        'ķ' => "k",
        'ĺ' | 'ļ' | 'ľ' | 'ŀ' | 'ł' => "l",
        'ñ' | 'ń' | 'ņ' | 'ň' => "n",
        'ò'..='ö' | 'ø' | 'ō' | 'ŏ' | 'ő' | 'ǒ' => "o",
        'œ' => "oe",
        'ŕ' | 'ŗ' | 'ř' => "r",
        'ś' | 'ŝ' | 'ş' | 'š' | 'ș' => "s",
        'ß' => "ss",
        'ţ' | 'ť' | 'ŧ' | 'ț' => "t",
        'þ' => "th",
        'ù'..='ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' | 'ǔ' => "u",
        'ŵ' => "w",
        'ý' | 'ÿ' | 'ŷ' => "y",
        'ź' | 'ż' | 'ž' => "z",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matching_rules() {
        let find = |query: &str, name: &str, link: &str| {
            let query = Query::new(query).expect("the query has words");
            query.find(&Entry::new(name, link))
        };
        let by_name = |query, name| find(query, name, "").map(|found| found.level);

        let found = [
            (Level::Exact, "tire", "Tire chains"),
            (Level::Exact, "WINTER", "winter tires"),
            (Level::Exact, "desk lamp", "Lamp for desk"),
            (Level::Exact, "cafe", "Café grinder"),
            (Level::Exact, "café", "Cafe\u{301} grinder"),
            (Level::Exact, "strasse", "Straße map"),
            (Level::Exact, "usb-c", "USB-C cable"),
            (Level::Contains, "tir", "Satire book"),
            (Level::Contains, "ires", "Winter tires"),
            (Level::Contains, "ti", "Tire chains"),
            (Level::Contains, "tire win", "Winter tires"),
            // Replaced, swapped, added and missing letters.
            (Level::Close, "tyres", "Winter tires"),
            (Level::Close, "tyre", "Winter tires"),
            (Level::Close, "chians", "Tire chains"),
            (Level::Close, "lampp", "Desk lamp"),
            (Level::Close, "pean", "Pen"),
            (Level::Close, "headpphone", "Headphones"),
            (Level::Close, "hedphone", "Headphones"),
            (Level::Close, "tyres winter", "Winter tires"),
        ];
        for (level, query, name) in found {
            assert_eq!(by_name(query, name), Some(level), "{query} in {name}");
        }
        let missed = [
            ("ti", "Satire book"),
            ("a", "Headphones"),
            ("tre", "Tire chains"),
            ("pen", "Pan"),
            ("tyrse", "Winter tires"),
            ("lamp", "Laminate"),
            ("lamp", "Laptop"),
            ("mr.coffee", "Mr Potato"),
            ("tire gold", "Tire chains"),
        ];
        for (query, name) in missed {
            assert_eq!(by_name(query, name), None, "{query} in {name}");
        }
        assert!(Query::new(" - ").is_none());
        assert_eq!(by_name("2.5", "Drill 2 mm"), None);

        let link = "https://www.tool-shop.co.uk/garden/Ladder%20set/B08N5WRWNW.html?ref=winter";
        let by_link = |query| {
            find(query, "Steps", link).map(|found| {
                assert!(found.by_link);
                found.level
            })
        };
        for query in ["shop", "tool-shop.co.uk", "ladder set", "b08n5wrwnw", link] {
            assert_eq!(by_link(query), Some(Level::Exact), "{query}");
        }
        for query in ["gard", "adde", "b08n"] {
            assert_eq!(by_link(query), Some(Level::Contains), "{query}");
        }
        // Common parts, what follows the question mark, near misses, chance hits in a product
        // number, and short beginnings.
        for query in [
            "www", "https", "co", "uk", "html", "winter", "gardem", "5wr", "ga",
        ] {
            assert_eq!(by_link(query), None, "{query}");
        }

        // The link only adds what the name lacks, and comes after names of the same level.
        let name_first = find("steps", "Steps", "https://steps.example/").unwrap();
        let link_too = find("steps ladder", "Steps", link).unwrap();
        assert!(!name_first.by_link && link_too.by_link && name_first < link_too);
        assert!(link_too.level == Level::Exact && Level::Exact < Level::Contains);
    }
}
