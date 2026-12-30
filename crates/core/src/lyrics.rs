//! 시간에 맞춘 가사(LRC). LRCLIB에 제목과 가수로 묻고, 길이가 맞는 것을 골라 줄 단위로 읽음
use serde_json::Value;

/// 가사 한 줄과 그 줄이 시작하는 때(초)
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub at: f64,
    pub text: String,
}

/// 길이가 이보다 많이 다르면 다른 판으로 보고 쓰지 않음. 시간이 어긋난 가사는 없느니만 못함
const NEAR: f64 = 4.0;

/// `[01:02.50]` → 62.5. 숫자가 아니면 가수나 제목 같은 꼬리표
fn stamp(s: &str) -> Option<f64> {
    let (m, rest) = s.split_once(':')?;
    Some(m.trim().parse::<u32>().ok()? as f64 * 60.0 + rest.trim().replace(',', ".").parse::<f64>().ok()?)
}

/// LRC 글을 시작 순서대로. 한 줄에 시각이 여럿이면 그때마다 같은 줄이 나옴
pub fn parse(lrc: &str) -> Vec<Line> {
    let mut out = vec![];
    for row in lrc.lines() {
        let (mut rest, mut at) = (row.trim(), vec![]);
        while let Some((tag, after)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
            match stamp(tag) {
                Some(t) => at.push(t),
                None => break,
            }
            rest = after.trim_start();
        }
        let text = rest.trim();
        out.extend(at.into_iter().map(|at| Line { at, text: text.to_string() }));
    }
    out.sort_by(|a, b| a.at.total_cmp(&b.at));
    out
}

/// 지금 부르는 줄. 첫 줄 전이면 없음
pub fn current(lines: &[Line], now: f64) -> Option<usize> {
    lines.iter().rposition(|l| l.at <= now)
}

/// 검색 결과에서 시간에 맞춘 가사가 있고 길이가 가장 가까운 것. 길이를 모르면 첫 번째
pub fn pick(json: &str, duration: f64) -> Vec<Line> {
    let v: Value = serde_json::from_str(json).unwrap_or_default();
    let mut best: Option<(f64, &str)> = None;
    for e in v.as_array().into_iter().flatten() {
        let Some(text) = e["syncedLyrics"].as_str().filter(|t| !t.trim().is_empty()) else { continue };
        let off = if duration > 0.0 { (e["duration"].as_f64().unwrap_or(0.0) - duration).abs() } else { 0.0 };
        if off <= NEAR && best.is_none_or(|b| off < b.0) {
            best = Some((off, text));
        }
    }
    best.map(|b| parse(b.1)).unwrap_or_default()
}

/// 괄호와 그 안, 따옴표를 뺌: `'Tell Your World (Livetune)' Cover [MV]` → `Tell Your World Cover`
fn bare(s: &str) -> String {
    let (mut out, mut depth) = (String::new(), 0);
    for c in s.chars() {
        match c {
            '(' | '[' | '【' | '（' | '「' | '『' => depth += 1,
            ')' | ']' | '】' | '）' | '」' | '』' => depth = (depth - 1).max(0),
            '\'' | '"' | '‘' | '’' | '“' | '”' => {}
            c if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out
}
/// 영상 제목에 붙는 말을 떼어 낸 노래 이름과 가수. 영상은 `가수 - 제목`이나 `채널 | 제목`으로 적는 일이 많음
pub fn tidy(title: &str, artist: &str) -> (String, String) {
    let noise = ["official", "mv", "m/v", "music", "video", "lyric", "lyrics", "audio", "cover", "full", "ver", "ver.", "hd", "4k"];
    let words = |s: &str| s.split_whitespace().filter(|w| !noise.contains(&w.to_lowercase().as_str())).collect::<Vec<_>>().join(" ");
    let t = bare(title);
    let (mut who, mut what) = (words(&bare(artist).replace(" - Topic", "").replace("VEVO", "")), t.clone());
    for sep in [" - ", " | ", " – ", " — "] {
        if let Some((a, b)) = t.split_once(sep) {
            let (a, b) = (words(a), words(b));
            if !a.is_empty() && !b.is_empty() {
                (who, what) = (a, b);
                break;
            }
        }
    }
    (words(&what), who)
}

/// 물어볼 주소 둘: 제목과 가수로, 안 나오면 제목만으로
pub fn urls(title: &str, artist: &str) -> Vec<String> {
    let (t, a) = tidy(title, artist);
    if t.is_empty() {
        return vec![];
    }
    let e = crate::search::encode;
    let mut v = vec![];
    if !a.is_empty() {
        v.push(format!("https://lrclib.net/api/search?track_name={}&artist_name={}", e(&t), e(&a)));
    }
    v.push(format!("https://lrclib.net/api/search?q={}", e(&t)));
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_come_in_the_order_they_are_sung() {
        let v = parse("[ar:Somebody]\n[00:12.50]second\n[00:01.00] first\n[01:00.00][00:30.00]again\n\nno time\n[00:40.00]");
        let got: Vec<(f64, &str)> = v.iter().map(|l| (l.at, l.text.as_str())).collect();
        assert_eq!(got, [(1.0, "first"), (12.5, "second"), (30.0, "again"), (40.0, ""), (60.0, "again")]);
        assert_eq!((current(&v, 0.5), current(&v, 12.5), current(&v, 99.0)), (None, Some(1), Some(4)));
    }
    #[test]
    fn the_version_of_the_same_length_is_taken() {
        let json = r#"[{"duration":200,"syncedLyrics":"[00:01.00]long"},{"duration":182,"syncedLyrics":null,"plainLyrics":"x"},
            {"duration":181,"syncedLyrics":"[00:01.00]right"},{"duration":184,"syncedLyrics":"[00:01.00]near"}]"#;
        assert_eq!(pick(json, 182.0)[0].text, "right");
        assert!(pick(json, 240.0).is_empty());
        assert_eq!(pick(json, 0.0)[0].text, "long");
        assert!(pick("not json", 10.0).is_empty());
    }
    #[test]
    fn a_video_title_becomes_a_song() {
        assert_eq!(tidy("STELLIVE | 'Tell Your World (Livetune)' Cover", "스텔라이브 STELLIVE OFFICIAL"), ("Tell Your World".into(), "STELLIVE".into()));
        assert_eq!(tidy("Song Name (Official MV)", "Artist - Topic"), ("Song Name".into(), "Artist".into()));
        assert_eq!(tidy("【MV】노래", "가수"), ("노래".into(), "가수".into()));
        assert!(urls("[MV]", "x").is_empty());
        assert_eq!(urls("A B", "C")[0], "https://lrclib.net/api/search?track_name=A%20B&artist_name=C");
    }
}
