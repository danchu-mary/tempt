//! English is the source language; the key is the English text itself.
//!
//! A language is one file in `lang/` plus one line in `LOCALES`. The file holds `@meta = value` lines (how the language
//! names its days and months, which plural rule it follows) and `English = translation` lines. Forms of a number
//! are a line with `one|many` as the key and one form per `|` as the value. The number goes in front, or where a form has `{}`.
//!
//! The `@add_` lines are what somebody writes in that language when they add an appointment or a timer: words or phrases with
//! commas between them. They are understood next to the English ones.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::OnceLock;

/// What the user's setting says to follow the system.
pub const AUTO: &str = "auto";

/// The one that is always there, and the one every text falls back to.
const SOURCE: usize = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rule {
    /// Always the same.
    One,
    /// `1` against the rest.
    OneOther,
    /// 0 and 1 against the rest.
    French,
    /// 1, 2-4, the rest.
    Czech,
    /// 1, 2-4, the rest, with the teens as the rest.
    Polish,
    /// 1 and 21, 2-4 and 22-24, the rest, with the teens as the rest.
    EastSlavic,
}
impl Rule {
    fn form(self, n: u64) -> usize {
        match (self, n % 10, n % 100) {
            (Rule::One, ..) => 0,
            (Rule::OneOther, ..) => (n != 1) as usize,
            (Rule::French, ..) => (n > 1) as usize,
            (Rule::Czech, ..) => match n {
                1 => 0,
                2..=4 => 1,
                _ => 2,
            },
            (Rule::Polish, ..) if n == 1 => 0,
            (Rule::EastSlavic, 1, t) if t != 11 => 0,
            (Rule::Polish | Rule::EastSlavic, 2..=4, t) if !(12..=14).contains(&t) => 1,
            (Rule::Polish | Rule::EastSlavic, ..) => 2,
        }
    }
    #[cfg(test)]
    fn forms(self) -> usize {
        match self {
            Rule::One => 1,
            Rule::OneOther | Rule::French => 2,
            Rule::Czech | Rule::Polish | Rule::EastSlavic => 3,
        }
    }
}

type Phrases = Vec<&'static str>;
/// What somebody writes to add something, see `quickadd`.
#[derive(Default)]
pub struct Words {
    pub today: Phrases,
    pub tomorrow: Phrases,
    pub after_tomorrow: Phrases,
    /// From Monday on.
    pub days: Vec<Phrases>,
    /// Those of the days that are also ordinary words.
    pub short: Phrases,
    /// Stand before a day or a time and go with it, such as "on".
    pub joiners: Phrases,
    /// Those of them that only stand before a time.
    pub at: Phrases,
    pub am: Phrases,
    pub pm: Phrases,
    /// Between the hour and the minutes, or after the hour, such as `h` in `15h30`.
    pub clock: Phrases,
    /// Written together with a day or a time in front of them, such as the `に` of `明日に`.
    pub particles: Phrases,
    /// Words are not kept apart.
    pub no_spaces: bool,
    pub hours: Phrases,
    pub minutes: Phrases,
    pub seconds: Phrases,
    pub timer: Phrases,
}
impl Words {
    fn set(&mut self, name: &str, value: &'static str) {
        let list = |v: &'static str| v.split(',').map(str::trim).filter(|w| !w.is_empty()).collect::<Phrases>();
        let to = match name {
            "today" => &mut self.today,
            "tomorrow" => &mut self.tomorrow,
            "after_tomorrow" => &mut self.after_tomorrow,
            "days" => return self.days = value.split('|').map(list).collect(),
            "short" => &mut self.short,
            "joiners" => &mut self.joiners,
            "at" => &mut self.at,
            "am" => &mut self.am,
            "pm" => &mut self.pm,
            "clock" => &mut self.clock,
            "particles" => &mut self.particles,
            "spaces" => return self.no_spaces = value == "no",
            "hours" => &mut self.hours,
            "minutes" => &mut self.minutes,
            "seconds" => &mut self.seconds,
            "timer" => &mut self.timer,
            _ => return,
        };
        *to = list(value);
    }
}

/// What the `@` lines at the top of a file say.
struct Head {
    name: &'static str,
    /// What Windows calls it, such as `pl`, or `zh-TW` and `zh-HK`. The code, when the file does not say.
    tags: Vec<&'static str>,
    rule: Rule,
    decimal_comma: bool,
    /// `{}%`, unless the sign stands elsewhere.
    percent: &'static str,
    /// How a date is written, with `{weekday}`, `{day}` and `{month}`.
    long_date: &'static str,
    /// The same with `{month}` and `{year}`.
    month_year: &'static str,
    months: Vec<&'static str>,
    months_nominative: Vec<&'static str>,
    days: Vec<&'static str>,
    days_short: Vec<&'static str>,
    /// What stands for days, hours, minutes and seconds.
    units: Vec<&'static str>,
    words: Words,
}
struct Texts {
    one: HashMap<&'static str, &'static str>,
    forms: HashMap<&'static str, Vec<&'static str>>,
}

fn list(v: &'static str) -> Vec<&'static str> {
    v.split('|').map(str::trim).collect()
}

/// The `key = value` lines that begin with `@`, or the others.
fn lines(source: &'static str, head: bool) -> impl Iterator<Item = (&'static str, &'static str)> {
    // #으로 시작하는 줄은 설명, 빈 줄은 구분
    let lines = source.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).skip_while(move |l| !head && l.starts_with('@')).take_while(move |l| !head || l.starts_with('@'));
    lines.filter_map(|l| l.trim_start_matches('@').split_once(" = ")).map(|(k, v)| (k, v.split("  # ").next().unwrap_or(v).trim()))
}

impl Head {
    fn parse(source: &'static str) -> Head {
        let mut c = Head {
            name: "",
            tags: vec![],
            rule: Rule::OneOther,
            decimal_comma: false,
            percent: "{}%",
            long_date: "{weekday}, {month} {day}",
            month_year: "{month} {year}",
            months: vec![],
            months_nominative: vec![],
            days: vec![],
            days_short: vec![],
            units: vec![],
            words: Words::default(),
        };
        for (key, value) in lines(source, true) {
            match key {
                "name" => c.name = value,
                "tags" => c.tags = list(value),
                "plural" => {
                    c.rule = match value {
                        "one" => Rule::One,
                        "french" => Rule::French,
                        "czech" => Rule::Czech,
                        "polish" => Rule::Polish,
                        "east-slavic" => Rule::EastSlavic,
                        _ => Rule::OneOther,
                    }
                }
                "decimal" => c.decimal_comma = value == ",",
                "percent" => c.percent = value,
                "long_date" => c.long_date = value,
                "month_year" => c.month_year = value,
                "months" => c.months = list(value),
                "months_nominative" => c.months_nominative = list(value),
                "days" => c.days = list(value),
                "days_short" => c.days_short = list(value),
                "units" => c.units = list(value),
                k => {
                    if let Some(k) = k.strip_prefix("add_") {
                        c.words.set(k, value);
                    }
                }
            }
        }
        c
    }
}
impl Texts {
    fn parse(source: &'static str) -> Texts {
        let (forms, one): (Vec<_>, Vec<_>) = lines(source, false).partition(|(k, _)| k.contains('|'));
        Texts { one: one.into_iter().collect(), forms: forms.into_iter().map(|(k, v)| (k, list(v))).collect() }
    }
}

pub struct Locale {
    /// What the settings file and `--render` call it, such as `pl`.
    pub code: &'static str,
    source: &'static str,
    /// Read when they are needed: of most languages that is only the head, to find the one Windows is in.
    head: OnceLock<Head>,
    texts: OnceLock<Texts>,
    /// 사용자가 고친 문구, 원래 문구보다 먼저 씀
    own: OnceLock<Texts>,
}
impl Locale {
    const fn new(code: &'static str, source: &'static str) -> Locale {
        Locale { code, source, head: OnceLock::new(), texts: OnceLock::new(), own: OnceLock::new() }
    }
    fn head(&self) -> &Head {
        self.head.get_or_init(|| Head::parse(self.source))
    }
    fn texts(&self) -> &Texts {
        self.texts.get_or_init(|| Texts::parse(self.source))
    }
    pub fn words(&self) -> &Words {
        &self.head().words
    }
    /// In its own language, as the list of languages shows it.
    pub fn name(&self) -> &'static str {
        self.head().name
    }
}

macro_rules! languages {
    ($($code:literal)*) => {
        static LOCALES: [Locale; [$($code),*].len()] = [$(Locale::new($code, include_str!(concat!("lang/", $code, ".txt")))),*];
    };
}
// English first, then by name. A new language is added here and gets its file in `lang/`.
// StellaDesk는 영어, 일본어, 한국어만 지원
languages!("en" "ja" "ko");

/// 시스템 언어가 셋 중 어느 것도 아닐 때 쓰는 언어
const FALLBACK: &str = "ko";

pub fn locales() -> &'static [Locale] {
    &LOCALES
}
pub fn find(code: &str) -> Option<&'static Locale> {
    LOCALES.iter().find(|l| l.code == code)
}

static LANGUAGE: AtomicUsize = AtomicUsize::new(SOURCE);

fn current() -> &'static Locale {
    &LOCALES[LANGUAGE.load(Ordering::Relaxed)]
}

/// An unknown code leaves the language English.
pub fn set_language(code: &str) {
    LANGUAGE.store(LOCALES.iter().position(|l| l.code == code).unwrap_or(SOURCE), Ordering::Relaxed);
}
pub fn language_code() -> &'static str {
    current().code
}
/// The tag of the language in use, for what draws the letters: the same sign looks different in Chinese and Japanese.
pub fn tag() -> &'static str {
    current().head().tags.first().copied().unwrap_or(language_code())
}
/// Which of the languages Windows means by a name such as `pl-PL`.
fn place(name: &str) -> Option<usize> {
    let name = name.to_ascii_lowercase().replace('_', "-");
    let fits = |tag: &str| name.strip_prefix(tag.to_ascii_lowercase().as_str()).is_some_and(|rest| rest.is_empty() || rest.starts_with('-')).then_some(tag.len());
    // The most precise one: `zh-TW` rather than `zh`.
    let best = |l: &Locale| if l.head().tags.is_empty() { fits(l.code) } else { l.head().tags.iter().filter_map(|t| fits(t)).max() };
    LOCALES.iter().enumerate().filter_map(|(i, l)| Some((best(l)?, i))).max_by_key(|x| x.0).map(|x| x.1)
}
/// The language Windows shows itself in, by its name there. Korean if it is none of ours.
pub fn detect(name: &str) -> &'static str {
    place(name).map_or(FALLBACK, |i| LOCALES[i].code)
}
/// The languages somebody has a keyboard for, one bit for each.
static TYPED: AtomicU64 = AtomicU64::new(0);

/// Sets the languages the user writes in, by their names in Windows. They need not be the one on the screen.
pub fn set_typed(names: &[String]) {
    TYPED.store(names.iter().filter_map(|n| place(n)).fold(0, |all, i| all | 1 << i), Ordering::Relaxed);
}
/// What the user chose, or the language of the system for `auto` and for what is no longer known.
pub fn resolve(setting: &str, system: &str) -> &'static str {
    find(setting).or_else(|| find(system)).map_or(FALLBACK, |l| l.code)
}
pub fn decimal_comma() -> bool {
    current().head().decimal_comma
}

pub fn tr(en: &'static str) -> &'static str {
    let c = current();
    c.own.get().and_then(|t| t.one.get(en)).or_else(|| c.texts().one.get(en)).copied().unwrap_or(en)
}
/// 프로그램에 들어 있는 언어 파일의 내용
pub fn source(code: &str) -> Option<&'static str> {
    find(code).map(|l| l.source)
}
/// 사용자가 고친 언어 파일을 얹음. `영어 문구 = 바꿀 문구` 줄만 읽고, 시작할 때 한 번만 받음
pub fn set_own(code: &str, text: String) {
    if let Some(l) = find(code) {
        let _ = l.own.set(Texts::parse(Box::leak(text.into_boxed_str())));
    }
}
/// Whether every language other than English has this text.
pub fn known(en: &str) -> bool {
    LOCALES.iter().skip(1).all(|l| l.texts().one.contains_key(en))
}

/// What to understand: English, the language in use, and those the user has a keyboard for.
pub fn words() -> Vec<&'static Words> {
    let (now, typed) = (LANGUAGE.load(Ordering::Relaxed), TYPED.load(Ordering::Relaxed));
    LOCALES.iter().enumerate().filter(|(i, _)| *i == SOURCE || *i == now || typed >> i & 1 == 1).map(|(_, l)| l.words()).collect()
}
/// `1 file`, `2 files`: the forms of the language are under `one|many` in its file, English is used without them.
pub fn plural(n: u64, one: &str, many: &str) -> String {
    let c = current();
    let key = format!("{one}|{many}");
    let forms = c.own.get().and_then(|t| t.forms.get(key.as_str())).or_else(|| c.texts().forms.get(key.as_str()));
    let form = forms.and_then(|f| f.get(c.head().rule.form(n)).copied());
    match form.unwrap_or(if n == 1 { one } else { many }) {
        f if f.contains("{}") => f.replace("{}", &n.to_string()),
        f => format!("{n} {f}"),
    }
}

/// `50%`, or `%50` in Turkish.
pub fn percent(n: impl std::fmt::Display) -> String {
    current().head().percent.replace("{}", &n.to_string())
}

/// A name from the list of the language, or from English where it has none.
fn name(of: fn(&Head) -> &Vec<&'static str>, i: usize) -> &'static str {
    of(current().head()).get(i).or_else(|| of(LOCALES[SOURCE].head()).get(i)).copied().unwrap_or_default()
}
pub fn weekday(w: usize) -> &'static str {
    name(|c| &c.days, w % 7)
}
pub fn weekday_short(w: usize) -> &'static str {
    name(|c| &c.days_short, w % 7)
}
pub fn month(m: u8) -> &'static str {
    name(|c| &c.months_nominative, (m.max(1) as usize - 1) % 12)
}
/// `December 2026`.
pub fn month_year(d: crate::date::Date) -> String {
    current().head().month_year.replace("{month}", month(d.m)).replace("{year}", &d.y.to_string())
}
/// Polish names of days are written small, but not at the beginning of a line.
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// `Thursday, December 24` / `czwartek, 24 grudnia`.
pub fn long_date(d: crate::date::Date) -> String {
    let month = name(|c| &c.months, (d.m.max(1) as usize - 1) % 12);
    current().head().long_date.replace("{weekday}", weekday(d.weekday())).replace("{day}", &d.d.to_string()).replace("{month}", month)
}

pub fn span(secs: i64) -> String {
    duration_units(crate::date::span(secs))
}
pub fn exact(secs: i64) -> String {
    duration_units(crate::date::exact(secs))
}
fn duration_units(s: String) -> String {
    let units = &current().head().units;
    s.chars().map(|c| ["d", "h", "m", "s"].iter().position(|u| u.starts_with(c)).and_then(|i| units.get(i)).map_or(c.to_string(), |u| u.to_string())).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn an_example_after_a_text_is_not_shown() {
        // 줄 끝의 예시와 설명 줄은 문구에 들어가지 않음
        let t = Texts::parse("# 설명\n\nThis is {} = {}를 소개합니다  # 예: StellaDesk를 소개합니다\nA # B = 가 # 나\n");
        assert_eq!(t.one["This is {}"], "{}를 소개합니다");
        assert_eq!(t.one["A # B"], "가 # 나");
        assert_eq!(t.one.len(), 2);
    }
    #[test]
    fn own_wording_comes_first() {
        // 머리말 줄은 건너뛰고 문구만 읽음
        let t = Texts::parse("@name = x\nStart = 열기\nwindow|windows = 창 {}\n");
        assert_eq!(t.one.get("Start"), Some(&"열기"));
        assert!(t.forms.contains_key("window|windows") && !t.one.contains_key("name"));
        assert!(source("ko").is_some_and(|s| s.contains("@name = 한국어")) && source("xx").is_none());
    }
    use super::*;
    use std::collections::HashSet;

    // The language is one for the whole program, so the tests that change it take turns.
    fn alone() -> std::sync::MutexGuard<'static, ()> {
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    #[test]
    fn plurals_and_dates() {
        let _g = alone();
        let f = |n| plural(n, "window", "windows");
        set_language("en");
        assert_eq!((f(1), f(2)), ("1 window".into(), "2 windows".into()));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "Thursday, December 24");
        assert_eq!(tr("Settings"), "Settings");
        assert_eq!((weekday_short(0), weekday_short(7), month(12)), ("Mon", "Mon", "December"));
        assert_eq!(language_code(), "en");
        assert!(!decimal_comma());
        assert_eq!(exact(90), "1m 30s");

        set_language("ko");
        assert_eq!((f(1), f(5)), ("창 1개".into(), "창 5개".into()));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "12월 24일 목요일");
        assert_eq!(tr("Settings"), "설정");
        assert_eq!(tr("A missing translation"), "A missing translation");
        assert_eq!(language_code(), "ko");
        assert_eq!(plural(3, "a thing", "things"), "3 things");

        set_language("ja");
        assert_eq!(tr("Settings"), "設定");
        assert_eq!(language_code(), "ja");

        set_language("klingon");
        assert_eq!(language_code(), "en");
    }
    #[test]
    fn the_system_language_and_the_choice() {
        assert_eq!(["ko-KR", "ja", "JA_jp", "en-US", "jat-MG", ""].map(detect), ["ko", "ja", "ja", "en", "ko", "ko"]);
        assert_eq!([resolve("auto", "ja"), resolve("ko", "ja"), resolve("klingon", "ja"), resolve("klingon", "klingon"), resolve("en", "ja")], ["ja", "ko", "ja", "ko", "en"]);
    }
    #[test]
    fn every_name_of_a_language_in_windows() {
        // 셋이 아닌 언어는 한국어로
        let some = [("ko-KR", "ko"), ("ja-JP", "ja"), ("en-GB", "en"), ("sv-SE", "ko"), ("zh-TW", "ko"), ("de-AT", "ko")];
        for (name, code) in some {
            assert_eq!(detect(name), code, "{name}");
        }
    }
    #[test]
    fn numbers_and_dates_of_other_languages() {
        let _g = alone();
        let d = crate::date::Date::new(2026, 12, 24);
        let all = [("ja", "12月24日 木曜日", "2026年12月", "5 個のウィンドウ"), ("ko", "12월 24일 목요일", "2026년 12월", "창 5개")];
        for (code, day, month, windows) in all {
            set_language(code);
            assert_eq!([long_date(d), month_year(d), plural(5, "window", "windows")], [day, month, windows].map(String::from), "{code}");
        }
        set_language("en");
    }
    #[test]
    fn catalogs_are_whole() {
        assert_eq!(LOCALES[SOURCE].code, "en");
        assert!(LOCALES[SOURCE].texts().one.is_empty());
        let codes: HashSet<_> = LOCALES.iter().map(|l| l.code).collect();
        assert_eq!(codes.len(), LOCALES.len(), "a code is used twice");
        let mut tags = HashSet::new();
        for l in &LOCALES {
            let c = l.head();
            assert!(!c.name.is_empty(), "{}: no name", l.code);
            assert!(c.tags.iter().all(|t| tags.insert(t)), "{}: a tag is used twice", l.code);
            for (what, n, v) in [("months", 12, &c.months), ("months_nominative", 12, &c.months_nominative), ("days", 7, &c.days), ("days_short", 7, &c.days_short), ("units", 4, &c.units)] {
                assert_eq!(v.len(), n, "{}: {what}", l.code);
                assert!(v.iter().all(|x| !x.is_empty()), "{}: {what} has an empty one", l.code);
            }
            assert_eq!(c.percent.matches("{}").count(), 1, "{}: percent", l.code);
            assert!(["{weekday}", "{day}", "{month}"].iter().all(|p| c.long_date.contains(p)), "{}: long_date", l.code);
            assert!(["{month}", "{year}"].iter().all(|p| c.month_year.contains(p)), "{}: month_year", l.code);
            let w = &c.words;
            assert!(w.days.len() == 7 && w.days.iter().chain([&w.today, &w.tomorrow, &w.hours, &w.minutes, &w.seconds, &w.timer]).all(|p| !p.is_empty()), "{}: @add_", l.code);
            assert!(w.short.iter().all(|s| w.days.iter().any(|d| d.contains(s))) && w.at.iter().all(|a| w.joiners.contains(a)), "{}: @add_short or @add_at", l.code);
        }
        let first = find("ko").unwrap().texts();
        for l in LOCALES.iter().skip(1) {
            let c = l.texts();
            let mut lines = HashSet::new();
            for line in l.source.lines().filter(|l| !l.is_empty() && !l.starts_with(['@', '#'])) {
                let (key, value) = line.split_once(" = ").expect("invalid translation entry");
                assert!(lines.insert(key), "{}: duplicate key: {key}", l.code);
                assert!(!value.trim().is_empty(), "{}: empty translation: {key}", l.code);
                if key.contains('|') {
                    assert_eq!(c.forms[key].len(), l.head().rule.forms(), "{}: forms of {key}", l.code);
                    assert!(c.forms[key].iter().all(|f| !f.is_empty()), "{}: empty form of {key}", l.code);
                } else {
                    assert_eq!(key.matches("{}").count(), value.matches("{}").count(), "{}: placeholders: {key}", l.code);
                }
            }
            let (a, b): (HashSet<_>, HashSet<_>) = (c.one.keys().collect(), first.one.keys().collect());
            assert_eq!(a, b, "{}: not the same texts as {}", l.code, "ko");
            let (a, b): (HashSet<_>, HashSet<_>) = (c.forms.keys().collect(), first.forms.keys().collect());
            assert_eq!(a, b, "{}: not the same forms as {}", l.code, "ko");
        }
    }
}
