//! Deterministic detectors that run on OCR output.
//!
//! OCR of long random strings is imperfect: underscores vanish, stray spaces
//! appear, `0`/`O` and `l`/`1` swap. The patterns here therefore accept a
//! little noise. When in doubt they cover more, because the user reviews the
//! result and a missed secret costs more than an extra box.

use crate::category::Category;
use crate::geometry::Rect;
use crate::ocr::{OcrLine, OcrPage};
use crate::profile::{Profile, MAX_CUSTOM_RULES, MAX_PATTERN_LEN};
use crate::validate;
use regex::{Regex, RegexBuilder};
use serde::{Deserialize, Serialize};
use std::ops::Range;
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    Low,
    Medium,
    High,
}

/// Characters `start..end` of line `line`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub line: usize,
    pub start: usize,
    pub end: usize,
}

/// A match. Records where it is, never what it says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detection {
    pub category: Category,
    pub confidence: Confidence,
    pub spans: Vec<Span>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RuleError {
    #[error("rule \"{0}\" is not a valid pattern")]
    Invalid(String),
    #[error("rule \"{0}\" is too long or too complex")]
    TooComplex(String),
    #[error("rule \"{0}\" would match empty text")]
    MatchesEmpty(String),
    #[error("too many custom rules")]
    TooMany,
}

struct Line {
    text: String,
    /// Byte offset of each char, plus the total length.
    starts: Vec<usize>,
    chars: Vec<char>,
    bounds: Rect,
    /// Average character advance in pixels.
    advance: f32,
}

impl Line {
    fn new(src: &OcrLine) -> Self {
        let chars: Vec<char> = src.chars.iter().map(|c| normalize(c.ch)).collect();
        let mut text = String::with_capacity(chars.len());
        let mut starts = Vec::with_capacity(chars.len() + 1);
        for c in &chars {
            starts.push(text.len());
            text.push(*c);
        }
        starts.push(text.len());
        let bounds = src.bounds();
        let advance = bounds.w as f32 / chars.len().max(1) as f32;
        Self {
            text,
            starts,
            chars,
            bounds,
            advance,
        }
    }

    fn char_range(&self, bytes: Range<usize>) -> Range<usize> {
        let find = |b| self.starts.partition_point(|s| *s < b);
        find(bytes.start)..find(bytes.end)
    }

    fn slice(&self, r: Range<usize>) -> &str {
        &self.text[self.starts[r.start]..self.starts[r.end]]
    }

    fn len(&self) -> usize {
        self.chars.len()
    }

    fn before(&self, i: usize) -> Option<char> {
        i.checked_sub(1).map(|i| self.chars[i])
    }
}

/// Fold typographic look-alikes so patterns only deal with ASCII punctuation.
fn normalize(c: char) -> char {
    match c {
        '\u{2010}'..='\u{2015}' | '\u{2212}' => '-',
        '\u{201C}' | '\u{201D}' | '\u{201E}' | '«' | '»' => '"',
        '\u{2018}' | '\u{2019}' | '`' => '\'',
        '：' => ':',
        '＝' => '=',
        '＠' => '@',
        c if c.is_whitespace() => ' ',
        c => c,
    }
}

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("built-in pattern")
}

macro_rules! pattern {
    ($name:ident, $p:expr) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| re($p));
    };
}

// `_` is the character OCR loses most often, so separators inside known
// prefixes may be missing, a space, or a dash.
pattern!(
    VENDOR_TOKEN,
    concat!(
        r"(?:\b|_)(?:",
        r"gh[pousr][_ .\-]{0,2}[A-Za-z0-9?]{12,}", // GitHub
        r"|github[_ ]?pat[_ ]{0,2}[A-Za-z0-9_]{12,}",
        r"|glpat[- ]{1,2}[A-Za-z0-9_\-]{12,}", // GitLab
        r"|(?:AK|AS)[I1l]A ?[A-Z0-9]{8,}",     // AWS access key id
        r"|A[I1l]za[A-Za-z0-9_\-]{20,}",       // Google
        r"|xox[abposr]- ?[A-Za-z0-9\-]{10,}",  // Slack
        r"|[srp]k[_ ]{1,2}(?:live|test)[_ ]{1,2}[A-Za-z0-9]{8,}", // Stripe
        r"|whsec[_ ]{1,2}[A-Za-z0-9]{12,}",
        r"|sk-(?:proj-|ant-|svcacct-)?[A-Za-z0-9_\-]{12,}", // OpenAI, Anthropic
        r"|npm[_ ]{1,2}[A-Za-z0-9]{20,}",
        r"|pypi-[A-Za-z0-9_\-]{16,}",
        r"|hf[_ ]{1,2}[A-Za-z0-9]{20,}",
        r"|SG\. ?[A-Za-z0-9_\-]{10,}\. ?[A-Za-z0-9_\-]{10,}", // SendGrid
        r"|dop[_ ]v1[_ ][a-f0-9]{16,}",
        r")"
    )
);
pattern!(JWT, r"\be[yv]J ?[A-Za-z0-9_\-?]{6,}");
pattern!(
    BARE_SCHEME,
    r"(?i)uth[a-z]*[^a-z]+(?:bearer|basic)[^a-z0-9]*$"
);
pattern!(AUTH_SCHEME, r"(?i)\b(?:bearer|basic|token)[ :]+");
pattern!(
    SECRET_KEY,
    concat!(
        r"(?i)(?:",
        r"pass(?:word|wd|phrase|code)?|pwd|secret|token|credentials?",
        r"|api[_ \-]?key|access[_ \-]?key(?:[_ \-]?id)?|private[_ \-]?key|client[_ \-]?secret",
        r"|auth(?:orization)?[_ \-]?(?:key|token)?|parola|[sş]ifre",
        r")(?:[_ \-]?(?:key|id|value|hash))?"
    )
);
// `NEXT_VARIABLE=`, including separators that OCR misreads.
pattern!(ENV_NAME, r"^[A-Z][A-Z0-9]+(?:[_ ][A-Z0-9]{2,})+ ?[=:;\-]");
pattern!(PEM_BEGIN, r"BEGIN[A-Z ]*PRIVATE ?KEY");
pattern!(PEM_END, r"END[A-Z ]*PRIVATE ?KEY");
pattern!(
    URL_USERINFO,
    r"[a-z][a-z0-9+.\-]{1,15}:/ ?/ ?([^\s/@:]{1,64}:[^\s/@]{1,128})@"
);
// The same with the '@' lost by OCR: anything after "user:" that is not a port.
pattern!(
    URL_USERINFO_LOOSE,
    r"[a-z][a-z0-9+.\-]{1,15}:/ ?/ ?([A-Za-z0-9._\-]{1,64}:([^\s/@]{4,160}))"
);
pattern!(
    EMAIL,
    concat!(
        r"[A-Za-z0-9._%+\-]+(?:[._+\-] [A-Za-z0-9._%+\-]+)? ?[@©®] ?",
        r"[A-Za-z0-9\-]+(?: [A-Za-z0-9\-]{1,6})?(?: ?\. ?[A-Za-z0-9\-]+){0,3}",
        r" ?\. ?(?:[A-Za-z]{2,12})\b"
    )
);
pattern!(EMAIL_KEY, r"(?i)(?:\b|_)e-?mail(?:[_ ]?addr(?:ess)?)?");
pattern!(
    KNOWN_TLD,
    r"(?i)\. ?(?:com|net|org|io|dev|app|ai|co|edu|gov|mil|info|biz|me|tv|uk|us|de|fr|es|it|nl|tr|eu|ch|at|se|no|pl|ca|au|jp|in|br|test|example|invalid|local)$"
);
pattern!(
    IPV4,
    r"(\d{1,3})\. ?(\d{1,3})\. ?(\d{1,3})\. ?(\d{1,3})(?:/\d{1,2}|:\d{2,5})?"
);
// One dot lost by OCR: 198.51100.23
pattern!(IPV4_FUSED, r"(\d{1,3})\.(\d{4,6})\.(\d{1,3})");
pattern!(
    IPV6,
    r"[0-9A-Fa-f:]*:[0-9A-Fa-f:]*(?:%[a-z0-9]+)?(?:/\d{1,3})?"
);
pattern!(
    VERSION_WORD,
    r"(?i)\b(?:version|ver\.?|v|build|release|s[uü]r[uü]m)[ :=]*$"
);
pattern!(PHONE, r"[+(]?\d[\d ().\-]{6,20}\d");
pattern!(
    PHONE_KEY,
    r"(?i)(?:phone|tel(?:ephone)?|mobile|cell|gsm|fax|call|cep|telefon|sms|whatsapp)[a-z]*[ .:=#]*$"
);
pattern!(
    DATE,
    r"\b(?:(?:19|20)\d{2}[-./ ]\d{1,2}[-./ ]\d{1,2}|\d{1,2}[-./ ]\d{1,2}[-./ ](?:19|20)\d{2})\b"
);
pattern!(CARD, r"\d(?:[ \-]?\d){11,18}");
pattern!(IBAN, r"\b[A-Z]{2} ?\d{2}(?: ?[A-Z0-9]){11,30}");
pattern!(
    HOSTNAME,
    concat!(
        r"(?i)\b(?:(?:[a-z0-9][a-z0-9\-]{0,62}\.)+",
        r"|(?:[a-z0-9][a-z0-9\-]{0,62}\.)+[a-z0-9\-]{1,63}\. )", // one stray OCR space
        r"(?:internal|intranet|corp|lan|localdomain|local|home\.arpa|private)\b(?:[;.]?: ?\d{2,5})?",
        // Unambiguous suffixes, so stray spaces around every dot are fine.
        r"|\b(?:[a-z0-9][a-z0-9\-]{0,62}\. ?){1,5}(?:internal|intranet|localdomain)\b(?:[;.]?: ?\d{2,5})?"
    )
);
pattern!(
    USER_PATH,
    r"(?i)(?:/Users/|/home/|\b[A-Z]:[\\/]+Users[\\/]+)([^\s/\\:]+)"
);
pattern!(RANDOM_RUN, r"[A-Za-z0-9_\-+/=]{24,}");

/// Values that follow a key but are documentation, not secrets.
const PLACEHOLDERS: [&str; 14] = [
    "null",
    "none",
    "nil",
    "true",
    "false",
    "undefined",
    "required",
    "optional",
    "string",
    "empty",
    "hidden",
    "redacted",
    "yes",
    "no",
];

enum Rule {
    Literal(Regex),
    Pattern(Regex),
}

/// A compiled [`Profile`].
pub struct Detector {
    profile: Profile,
    regions: Vec<phonenumber::country::Id>,
    rules: Vec<Rule>,
}

impl Detector {
    pub fn new(profile: &Profile) -> Result<Self, RuleError> {
        if profile.custom_patterns.len() + profile.custom_terms.len() > MAX_CUSTOM_RULES {
            return Err(RuleError::TooMany);
        }
        let mut rules = Vec::new();
        for (i, term) in profile.custom_terms.iter().enumerate() {
            let words: Vec<String> = term.split_whitespace().map(regex::escape).collect();
            if words.is_empty() {
                continue;
            }
            // Never echo the term itself in an error.
            let name = format!("term {}", i + 1);
            rules.push(Rule::Literal(bounded(&name, &words.join(" *"), true)?));
        }
        for p in &profile.custom_patterns {
            rules.push(Rule::Pattern(bounded(&p.name, &p.pattern, false)?));
        }
        let regions = profile
            .phone_regions
            .iter()
            .filter_map(|r| r.parse().ok())
            .collect();
        Ok(Self {
            profile: profile.clone(),
            regions,
            rules,
        })
    }

    fn on(&self, c: Category) -> bool {
        self.profile.categories.contains(&c)
    }

    pub fn detect(&self, page: &OcrPage) -> Vec<Detection> {
        // Not filtered: indices must keep matching `page.lines`.
        let lines: Vec<Line> = page.lines.iter().map(Line::new).collect();
        let mut out = Vec::new();
        for (i, line) in lines.iter().enumerate() {
            if self.on(Category::ApiKey) {
                vendor_tokens(&lines, i, &mut out);
            }
            if self.on(Category::Password) {
                key_values(&lines, i, &mut out);
                url_credentials(line, i, &mut out);
            }
            if self.on(Category::RandomString) {
                random_runs(&lines, i, &mut out);
            }
            if self.on(Category::Email) {
                emails(line, i, &mut out);
            }
            self.numbers(line, i, &mut out);
            if self.on(Category::Hostname) {
                simple(&HOSTNAME, 0, Category::Hostname, line, i, &mut out);
            }
            if self.on(Category::UserPath) {
                simple(&USER_PATH, 1, Category::UserPath, line, i, &mut out);
            }
            if self.on(Category::Custom) {
                for rule in &self.rules {
                    let (Rule::Literal(r) | Rule::Pattern(r)) = rule;
                    simple(r, 0, Category::Custom, line, i, &mut out);
                }
            }
        }
        out
    }

    /// Cards, IBANs, IP addresses and phone numbers compete for the same
    /// digits, so they are resolved together, most specific first.
    fn numbers(&self, line: &Line, i: usize, out: &mut Vec<Detection>) {
        let mut taken: Vec<Range<usize>> = Vec::new();
        let free = |r: &Range<usize>, taken: &[Range<usize>]| {
            taken.iter().all(|t| r.end <= t.start || r.start >= t.end)
        };
        let mut claim = |cat, conf, r: Range<usize>, taken: &mut Vec<Range<usize>>| {
            if self.on(cat) {
                out.push(single(cat, conf, i, r.clone()));
            }
            taken.push(r);
        };

        for m in IBAN.find_iter(&line.text) {
            let r = line.char_range(m.range());
            if let Some(end) = iban_end(line, r.start, r.end) {
                claim(Category::Iban, Confidence::High, r.start..end, &mut taken);
            }
        }
        for m in CARD.find_iter(&line.text) {
            let r = line.char_range(m.range());
            if !free(&r, &taken) || !digit_bounded(line, &r) {
                continue;
            }
            let digits: Vec<u8> = m.as_str().bytes().filter(u8::is_ascii_digit).collect();
            let issuer = matches!(digits[0], b'2'..=b'6');
            if issuer && validate::luhn(&digits) {
                claim(Category::Card, Confidence::High, r, &mut taken);
            } else if issuer && grouped_like_card(m.as_str()) {
                // Card layout but a failing checksum: one misread digit.
                claim(Category::Card, Confidence::Low, r, &mut taken);
            }
        }
        for c in IPV4.captures_iter(&line.text) {
            let r = line.char_range(c.get(0).expect("whole match").range());
            let octets: Vec<u16> = (1..=4).filter_map(|g| c[g].parse().ok()).collect();
            let valid = octets.len() == 4 && octets.iter().all(|o| *o <= 255);
            if !valid || !free(&r, &taken) || !digit_bounded(line, &r) {
                continue;
            }
            if VERSION_WORD.is_match(line.slice(0..r.start)) {
                continue;
            }
            let boring = octets[0] == 127 || octets[0] == 255 || octets.iter().all(|o| *o == 0);
            if boring {
                taken.push(r);
            } else {
                claim(Category::IpAddress, Confidence::High, r, &mut taken);
            }
        }
        for c in IPV4_FUSED.captures_iter(&line.text) {
            let r = line.char_range(c.get(0).expect("whole match").range());
            let octet = |s: &str| s.parse::<u16>().is_ok_and(|v| v <= 255);
            let middle = &c[2];
            let splits = (1..middle.len()).any(|i| octet(&middle[..i]) && octet(&middle[i..]));
            if splits
                && octet(&c[1])
                && octet(&c[3])
                && free(&r, &taken)
                && digit_bounded(line, &r)
                && !VERSION_WORD.is_match(line.slice(0..r.start))
            {
                claim(Category::IpAddress, Confidence::Low, r, &mut taken);
            }
        }
        for m in IPV6.find_iter(&line.text) {
            let r = line.char_range(m.range());
            let core = m.as_str().split(['%', '/']).next().unwrap_or_default();
            let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric());
            if core.matches(':').count() < 2
                || word(line.before(r.start))
                || word(line.chars.get(r.end).copied())
            {
                continue;
            }
            if let Ok(ip) = core.parse::<std::net::Ipv6Addr>() {
                if !ip.is_loopback() && !ip.is_unspecified() {
                    claim(Category::IpAddress, Confidence::High, r, &mut taken);
                }
            }
        }
        if !self.on(Category::Phone) {
            return;
        }
        for m in PHONE.find_iter(&line.text) {
            let r = line.char_range(m.range());
            if free(&r, &taken) && digit_bounded(line, &r) {
                if let Some(conf) = self.phone(m.as_str(), line.slice(0..r.start)) {
                    claim(Category::Phone, conf, r, &mut taken);
                }
            }
        }
    }

    fn phone(&self, s: &str, before: &str) -> Option<Confidence> {
        let digits = s.bytes().filter(u8::is_ascii_digit).count();
        if !(8..=15).contains(&digits) || DATE.is_match(s) {
            return None;
        }
        if s.starts_with('+') {
            // Written with a country code, so offer it even if the range is not
            // assigned; the numbering tables lag behind reality.
            return phonenumber::parse(None, s).ok().map(|n| {
                if n.is_valid() {
                    Confidence::High
                } else {
                    Confidence::Medium
                }
            });
        }
        let keyed = PHONE_KEY.is_match(before);
        if !keyed && !phone_layout(s) {
            return None; // order numbers and ids are far more common
        }
        self.regions
            .iter()
            .any(|region| phonenumber::parse(Some(*region), s).is_ok_and(|n| n.is_valid()))
            .then_some(if keyed {
                Confidence::High
            } else {
                Confidence::Medium
            })
    }
}

fn bounded(name: &str, pattern: &str, literal: bool) -> Result<Regex, RuleError> {
    if !literal && pattern.len() > MAX_PATTERN_LEN {
        return Err(RuleError::TooComplex(name.into()));
    }
    // The regex crate guarantees linear-time matching; the size limit bounds
    // the compiled program as well.
    let r = RegexBuilder::new(pattern)
        .case_insensitive(literal)
        .size_limit(1 << 20)
        .dfa_size_limit(1 << 20)
        .build()
        .map_err(|e| match e {
            regex::Error::CompiledTooBig(_) => RuleError::TooComplex(name.into()),
            _ => RuleError::Invalid(name.into()),
        })?;
    if r.is_match("") {
        return Err(RuleError::MatchesEmpty(name.into()));
    }
    Ok(r)
}

fn single(category: Category, confidence: Confidence, line: usize, r: Range<usize>) -> Detection {
    Detection {
        category,
        confidence,
        spans: vec![Span {
            line,
            start: r.start,
            end: r.end,
        }],
    }
}

fn simple(
    re: &Regex,
    group: usize,
    cat: Category,
    line: &Line,
    i: usize,
    out: &mut Vec<Detection>,
) {
    for c in re.captures_iter(&line.text) {
        if let Some(m) = c.get(group) {
            if !m.is_empty() {
                out.push(single(cat, Confidence::High, i, line.char_range(m.range())));
            }
        }
    }
}

fn digit_bounded(line: &Line, r: &Range<usize>) -> bool {
    let after = line.chars.get(r.end).copied();
    let after2 = line.chars.get(r.end + 1).copied();
    let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    let before_ok = match line.before(r.start) {
        Some('.') => !digit(r.start.checked_sub(2).map(|i| line.chars[i])),
        c => !digit(c),
    };
    before_ok && !digit(after) && !(after == Some('.') && digit(after2))
}

/// Without a `+` or a word like "Phone:" in front, only accept digits that
/// are laid out the way people write phone numbers.
fn phone_layout(s: &str) -> bool {
    let groups: Vec<usize> = s
        .split(|c: char| !c.is_ascii_digit())
        .map(str::len)
        .filter(|n| *n > 0)
        .collect();
    let trunk = (s.starts_with('0') && !s.starts_with("00")) || s.starts_with("(0");
    (trunk && groups.len() >= 2 && groups[0] <= 5) || matches!(groups[..], [3, 3, 4] | [1, 3, 3, 4])
}

fn grouped_like_card(s: &str) -> bool {
    let groups: Vec<usize> = s.split([' ', '-']).map(str::len).collect();
    groups == [4, 4, 4, 4]
}

/// The IBAN pattern is greedy; find the end that satisfies the checksum.
fn iban_end(line: &Line, start: usize, max_end: usize) -> Option<usize> {
    let mut compact = String::new();
    for (i, c) in line.chars.iter().enumerate().take(max_end).skip(start) {
        if *c != ' ' {
            compact.push(*c);
        }
        let country = compact.get(..2);
        if country.and_then(validate::iban_length) == Some(compact.len()) {
            return validate::iban(&compact).then_some(i + 1);
        }
    }
    None
}

// ---- tokens -------------------------------------------------------------

fn token_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || "_-+/=.~?|]".contains(c)
}

/// Extend `end` over the rest of a token, stepping across single spaces that
/// OCR inserted in the middle of it.
fn grow(line: &Line, start: usize, mut end: usize, secret_word: bool) -> usize {
    let n = line.len();
    loop {
        while end < n && token_char(line.chars[end]) {
            end += 1;
        }
        if end + 1 >= n || line.chars[end] != ' ' || end == start {
            return end;
        }
        let from = end + 1;
        let mut to = from;
        while to < n && token_char(line.chars[to]) {
            to += 1;
        }
        if to == from
            || !matches!(
                line.chars.get(to),
                None | Some(' ' | '"' | '\'' | ',' | ';' | ')')
            )
        {
            return end;
        }
        let chunk = line.slice(from..to);
        if chunk.contains('=') && !chunk.ends_with('=') {
            return end; // the next KEY=value pair
        }
        let prev = line.chars[end - 1];
        let joined = "_-+/".contains(prev) || "_-+/".contains(line.chars[from]) || {
            prev == '.' && (validate::looks_random(chunk) || chunk.len() <= 4)
        };
        let random = validate::looks_random(chunk) && chunk.len() >= 6;
        if (joined && (secret_word || validate::looks_random(chunk) || prev == '.')) || random {
            end = to;
        } else {
            return end;
        }
    }
}

/// Follow a token that was wrapped onto the lines below it.
///
/// Uses geometry rather than reading order, because OCR engines may order
/// blocks differently from how they appear.
fn follow_wraps(lines: &[Line], line: usize, end: usize, spans: &mut Vec<Span>) {
    let (mut cur, mut cur_end) = (line, end);
    let mut widest = lines[line].bounds.right();
    while spans.len() < 64 && cur_end == lines[cur].len() {
        let a = &lines[cur];
        let h = a.bounds.h as f32;
        let next = lines.iter().enumerate().find(|(j, b)| {
            let gap = (b.bounds.y - a.bounds.bottom()) as f32;
            let start_x = (b.bounds.x - lines[line].bounds.x).abs() as f32;
            let size = b.bounds.h as f32 / h;
            *j != cur
                && !spans.iter().any(|s| s.line == *j)
                && b.bounds.y > a.bounds.y + a.bounds.h / 2
                && gap < h * 1.3
                && start_x < a.advance * 2.5
                && (0.55..1.8).contains(&size)
        });
        let Some((j, b)) = next else { return };
        let run = b.chars.iter().take_while(|c| token_char(**c)).count();
        let ends_cleanly = matches!(
            b.chars.get(run),
            None | Some(' ' | '"' | '\'' | ',' | ';' | '}')
        );
        if run < 3 || !ends_cleanly {
            return;
        }
        let run = grow(b, 0, run, false);
        let chunk = b.slice(0..run);
        // Text only wraps when the line above it was full, so the short last
        // line of a wrapped value ends the search.
        let run_right = b.bounds.x as f32 + b.advance * run as f32;
        let edge = run_right.max(widest as f32) - a.advance * 3.0;
        let above_full = a.bounds.right() as f32 >= edge;
        widest = widest.max(b.bounds.right());
        let assignment = chunk.trim_end_matches('=').contains('=') || ENV_NAME.is_match(&b.text);
        if !above_full || assignment || !validate::looks_random(chunk) {
            return;
        }
        spans.push(Span {
            line: j,
            start: 0,
            end: run,
        });
        (cur, cur_end) = (j, run);
    }
}

fn token(lines: &[Line], i: usize, cat: Category, conf: Confidence, r: Range<usize>) -> Detection {
    let mut d = single(cat, conf, i, r.clone());
    follow_wraps(lines, i, r.end, &mut d.spans);
    d
}

fn vendor_tokens(lines: &[Line], i: usize, out: &mut Vec<Detection>) {
    let line = &lines[i];
    for m in VENDOR_TOKEN.find_iter(&line.text) {
        let mut r = line.char_range(m.range());
        if line.chars[r.start] == '_' {
            r.start += 1;
        }
        r.end = grow(line, r.start, r.end, false);
        // "ghost writers" and "sk-something-readable" are not tokens.
        if validate::looks_random(line.slice(r.clone())) || m.as_str().starts_with("AK") {
            out.push(token(lines, i, Category::ApiKey, Confidence::High, r));
        }
    }
    for m in JWT.find_iter(&line.text) {
        let r = line.char_range(m.range());
        let end = grow(line, r.start, r.end, false);
        if validate::looks_random(line.slice(r.start..end)) {
            out.push(token(
                lines,
                i,
                Category::ApiKey,
                Confidence::High,
                r.start..end,
            ));
        }
    }
    for m in AUTH_SCHEME.find_iter(&line.text) {
        let start = line.char_range(m.range()).end;
        let end = grow(line, start, start, false);
        if end - start >= 8 && validate::looks_random(line.slice(start..end)) {
            out.push(token(
                lines,
                i,
                Category::ApiKey,
                Confidence::High,
                start..end,
            ));
        }
    }
    if PEM_BEGIN.is_match(&line.text) {
        out.push(pem_block(lines, i));
    }
}

/// Cover everything from BEGIN PRIVATE KEY to the matching END line.
fn pem_block(lines: &[Line], i: usize) -> Detection {
    let first = &lines[i];
    let mut below: Vec<usize> = (0..lines.len())
        .filter(|j| {
            let b = lines[*j].bounds;
            b.y > first.bounds.y + first.bounds.h / 2
                && b.x < first.bounds.right()
                && b.right() > first.bounds.x
        })
        .collect();
    below.sort_by_key(|j| lines[*j].bounds.y);
    let whole = |j: usize| Span {
        line: j,
        start: 0,
        end: lines[j].len(),
    };
    let end = below.iter().position(|j| PEM_END.is_match(&lines[*j].text));
    let body = below.iter().enumerate().take_while(|(n, j)| match end {
        Some(e) => *n <= e,
        // No END in view: continue while lines still look like key material.
        None => validate::looks_random(&lines[**j].text) && !lines[**j].text.contains(' '),
    });
    let mut spans = vec![whole(i)];
    spans.extend(body.take(200).map(|(_, j)| whole(*j)));
    Detection {
        category: Category::ApiKey,
        confidence: Confidence::High,
        spans,
    }
}

fn random_runs(lines: &[Line], i: usize, out: &mut Vec<Detection>) {
    let line = &lines[i];
    for m in RANDOM_RUN.find_iter(&line.text) {
        let s = m.as_str();
        let digits = s.bytes().filter(u8::is_ascii_digit).count();
        let letters = s.bytes().filter(u8::is_ascii_alphabetic).count();
        // Long identifiers and paths have words in them; keys do not.
        let longest_word = s
            .split(|c: char| !c.is_ascii_lowercase())
            .map(str::len)
            .max()
            .unwrap_or(0);
        if digits >= 3 && letters >= 6 && longest_word < 7 {
            // Start at the value if the run swallowed a KEY= prefix, where OCR
            // may have turned the '=' into a dash.
            let skip = match (s.trim_end_matches('=').rfind('='), ENV_NAME.find(s)) {
                (Some(p), _) => p + 1,
                (None, Some(name)) => name.end(),
                _ => 0,
            };
            if s.len() - skip < 20 {
                continue;
            }
            let r = line.char_range(m.start() + skip..m.end());
            let end = grow(line, r.start, r.end, false);
            out.push(token(
                lines,
                i,
                Category::RandomString,
                Confidence::Medium,
                r.start..end,
            ));
        }
    }
}

// ---- key = value ----------------------------------------------------------

/// Parse the separator after a key. Returns where the value starts and
/// whether the separator was unambiguous.
fn separator(line: &Line, mut i: usize, key_upper: bool) -> Option<(usize, bool)> {
    let at = |i: usize| line.chars.get(i).copied();
    if matches!(at(i), Some('"' | '\'')) {
        i += 1; // closing quote of a JSON key
    }
    let spaced = at(i) == Some(' ');
    if spaced {
        i += 1;
    }
    let (next, clear) = match at(i)? {
        ':' | '=' => {
            let mut j = i + 1;
            while matches!(at(j), Some('=' | '>' | ':')) {
                j += 1;
            }
            (j, true)
        }
        '-' if at(i + 1) == Some('>') => (i + 2, true),
        // '=' misread as a dash, semicolon or, after capitals, as 'E'.
        '-' | ';' if !spaced => (i + 1, false),
        'E' if key_upper && !spaced && at(i + 1).is_some_and(|c| !c.is_ascii_uppercase()) => {
            (i + 1, false)
        }
        _ => return None,
    };
    let mut start = next;
    while at(start) == Some(' ') {
        start += 1;
    }
    Some((start, clear))
}

fn value_end(line: &Line, start: usize) -> usize {
    if let Some(q @ ('"' | '\'')) = line.chars.get(start).copied() {
        if let Some(close) = line.chars[start + 1..].iter().position(|c| *c == q) {
            return start + 2 + close;
        }
    }
    let run = line.chars[start..]
        .iter()
        .take_while(|c| !c.is_whitespace())
        .count();
    let mut end = start + run;
    while end > start + 1 && matches!(line.chars[end - 1], ',' | ';' | ')' | '}') {
        end -= 1;
    }
    if end == start + run {
        end = grow(line, start, end, true);
    }
    end
}

fn plausible_value(v: &str, clear: bool) -> bool {
    let bare = v.trim_matches(|c: char| !c.is_alphanumeric());
    if bare.chars().count() < 3 || PLACEHOLDERS.contains(&bare.to_ascii_lowercase().as_str()) {
        return false;
    }
    // References such as ${VAR} or process.env.X carry no secret.
    if v.contains("${") || v.contains("process.env") || v.contains("env(") {
        return false;
    }
    clear || bare.chars().any(|c| c.is_ascii_digit())
}

fn key_values(lines: &[Line], i: usize, out: &mut Vec<Detection>) {
    let line = &lines[i];
    for m in SECRET_KEY.find_iter(&line.text) {
        let r = line.char_range(m.range());
        if line.before(r.start).is_some_and(|c| c.is_lowercase())
            && !m.as_str().starts_with(char::is_uppercase)
        {
            continue; // "bypass", "tokenizer" style substrings
        }
        let upper = m.as_str().chars().any(|c| c.is_ascii_uppercase())
            && !m.as_str().chars().any(|c| c.is_ascii_lowercase());
        let Some((start, clear)) = separator(line, r.end, upper) else {
            continue;
        };
        if start >= line.len() {
            // "Password:" on its own: the value is a separate block to the right.
            if let Some((j, s, e)) = value_to_the_right(lines, i) {
                if plausible_value(lines[j].slice(s..e), true) {
                    out.push(single(Category::Password, Confidence::Medium, j, s..e));
                }
            }
            continue;
        }
        let mut start = start;
        if let Some(s) = AUTH_SCHEME.find(line.slice(start..line.len())) {
            if s.start() == 0 {
                start += s.as_str().chars().count(); // keep "Bearer" readable
            }
        }
        if start >= line.len() {
            continue;
        }
        let end = value_end(line, start);
        // "Authorization: Bearer" whose token is missing or already covered.
        if BARE_SCHEME.is_match(line.slice(r.start..end)) {
            continue;
        }
        // "auth:" on its own is common in prose and rarely names a secret.
        let weak = m.as_str().eq_ignore_ascii_case("auth");
        if weak && !validate::looks_random(line.slice(start..end)) {
            continue;
        }
        if plausible_value(line.slice(start..end), clear) {
            let conf = if clear {
                Confidence::High
            } else {
                Confidence::Medium
            };
            let mut d = single(Category::Password, conf, i, start..end);
            follow_wraps(lines, i, end, &mut d.spans);
            out.push(d);
        }
    }
}

fn value_to_the_right(lines: &[Line], i: usize) -> Option<(usize, usize, usize)> {
    let a = &lines[i];
    lines
        .iter()
        .enumerate()
        .filter(|(j, b)| {
            let overlap = a.bounds.bottom().min(b.bounds.bottom()) - a.bounds.y.max(b.bounds.y);
            let gap = b.bounds.x - a.bounds.right();
            *j != i
                && overlap * 2 > a.bounds.h.min(b.bounds.h)
                && gap >= -a.bounds.h
                && (gap as f32) < a.advance * 30.0
        })
        .min_by_key(|(_, b)| b.bounds.x)
        .map(|(j, b)| (j, 0, value_end(b, 0)))
}

fn url_credentials(line: &Line, i: usize, out: &mut Vec<Detection>) {
    if URL_USERINFO.is_match(&line.text) {
        return simple(&URL_USERINFO, 1, Category::Password, line, i, out);
    }
    for c in URL_USERINFO_LOOSE.captures_iter(&line.text) {
        let port = c[2].bytes().take_while(u8::is_ascii_digit).count();
        let is_port = port >= 2
            && c[2][port..]
                .chars()
                .next()
                .is_none_or(|c| !c.is_ascii_alphanumeric());
        if !is_port {
            let r = line.char_range(c.get(1).expect("group").range());
            out.push(single(Category::Password, Confidence::Medium, i, r));
        }
    }
}

// ---- email ----------------------------------------------------------------

fn emails(line: &Line, i: usize, out: &mut Vec<Detection>) {
    for m in EMAIL.find_iter(&line.text) {
        let mut r = line.char_range(m.range());
        let s = m.as_str();
        let tail_spaced = s
            .rsplit_once('.')
            .is_some_and(|(a, b)| a.ends_with(' ') || b.starts_with(' '));
        if tail_spaced && !KNOWN_TLD.is_match(s) {
            // "me@example.com. Thanks": drop the word after the full stop.
            let Some(dot) = s.rfind('.') else { continue };
            let head = s[..dot].trim_end();
            let domain = head.rsplit(['@', '©', '®']).next().unwrap_or_default();
            if !domain.contains('.') {
                continue;
            }
            r.end = r.start + head.chars().count();
        }
        // "ADMIN_EMAIL-user@host": the dash is a misread '=', keep the key.
        if let Some(k) = EMAIL_KEY.find(line.slice(r.clone())) {
            let key_end = r.start + line.slice(r.clone())[..k.end()].chars().count();
            if let Some((start, _)) = separator(line, key_end, true) {
                if start < r.end && line.chars[start..r.end].contains(&'@') {
                    r.start = start;
                }
            }
        }
        // "user=tay lor@host": in KEY=value the value starts at the '='.
        if line.before(r.start) == Some(' ') {
            let word = line.chars[..r.start - 1]
                .iter()
                .rev()
                .take_while(|c| token_char(**c) && **c != '=')
                .count();
            let from = r.start - 1 - word;
            if word > 0 && line.before(from) == Some('=') {
                r.start = from;
            }
        }
        out.push(single(Category::Email, Confidence::High, i, r));
    }
    // EMAIL=... where OCR lost the @ sign itself.
    for m in EMAIL_KEY.find_iter(&line.text) {
        let r = line.char_range(m.range());
        let upper = m.as_str().chars().all(|c| !c.is_ascii_lowercase());
        let Some((start, _)) = separator(line, r.end, upper) else {
            continue;
        };
        if start >= line.len() {
            continue;
        }
        let rest = line.slice(start..line.len());
        let stop = rest.char_indices().find_map(|(b, c)| {
            (c == '.' && KNOWN_TLD_AT_START.is_match(&rest[b..])).then(|| {
                b + KNOWN_TLD_AT_START
                    .find(&rest[b..])
                    .expect("just matched")
                    .end()
            })
        });
        if let Some(stop) = stop {
            let end = start + rest[..stop].chars().count();
            if end - start <= 64 {
                out.push(single(Category::Email, Confidence::Medium, i, start..end));
            }
        }
    }
}
pattern!(
    KNOWN_TLD_AT_START,
    r"(?i)^\. ?(?:com|net|org|io|dev|app|co|edu|gov|uk|de|fr|tr|eu)\b"
);
