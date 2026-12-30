//! 스텔라이브 멤버와 치지직 방송 상태 해석
//!
//! Smooth 원본에 없는 파일, StellaDesk에서 추가
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// 방송을 확인할 멤버
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Member {
    /// 로고 파일 이름으로도 쓰는 짧은 이름
    pub id: String,
    /// 한국어 이름, 일정을 찾을 때도 씀
    pub name: String,
    /// 영어 이름, 비면 한국어 이름
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub en: String,
    /// 일본어 이름, 비면 영어 이름
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ja: String,
    /// 치지직 채널, 16진수 32자
    pub channel: String,
}

/// 기본 멤버: id, 한국어, 영어, 일본어, 채널. 채널은 2026-12-29 치지직 기준
const MEMBERS: &[(&str, &str, &str, &str, &str)] = &[
    ("yuni", "아야츠노 유니", "Ayatsuno Yuni", "純角ユニ", "45e71a76e949e16a34764deb962f9d9f"),
    ("huya", "사키하네 후야", "Sakihane Huya", "咲羽風夜", "36ddb9bb4f17593b60f1b63cec86611d"),
    ("hina", "시라유키 히나", "Shirayuki Hina", "白雪ひな", "b044e3a3b9259246bc92e863e7d3f3b8"),
    ("mashiro", "네네코 마시로", "Neneko Mashiro", "ねねこましろ", "4515b179f86b67b4981e16190817c580"),
    ("lize", "아카네 리제", "Akane Lize", "朱音リゼ", "4325b1d5bbc321fad3042306646e2e50"),
    ("tabi", "아라하시 타비", "Arahashi Tabi", "荒波子タビ", "a6c4ddb09cdb160478996007bff35296"),
    ("shibuki", "텐코 시부키", "Tenko Shibuki", "天狐紫吹", "64d76089fba26b180d9c9e48a32600d9"),
    ("rin", "아오쿠모 린", "Aokumo Rin", "青雲凛", "516937b5f85cbf2249ce31b0ad046b0f"),
    ("nana", "하나코 나나", "Hanako Nana", "花子ナナ", "4d812b586ff63f8a2946e64fa860bbf5"),
    ("riko", "유즈하 리코", "Yuzuha Riko", "柚葉莉子", "8fd39bb8de623317de90654718638b10"),
    ("toa", "시즈키 토아", "Shizuki Toa", "紫月トア", "2299fad4bebb504b0978e1ec08b2f7d3"),
    ("rang", "코가네 랑", "Cogane Rang", "琥金朗", "c657aa3592260a2b59669a72ec151936"),
    ("hiyori", "하나요 히요리", "Hanayo Hiyori", "花音妃世璃", "49d2c3cf8f0b2843d934ec15e82bb54c"),
    ("mary", "토키노 메리", "Tokino Mary", "常乃メリ", "792acf9ca28b42918710327e14b06b68"),
];

/// 기본 멤버의 대표 색. 2026-12-30 stellarium.kr의 스텔라 페이지 기준
const COLOURS: &[(&str, u32)] = &[
    ("yuni", 0x6D78E2),
    ("huya", 0x59467C),
    ("hina", 0xEEDDC2),
    ("mashiro", 0x525054),
    ("lize", 0x8C2830),
    ("tabi", 0x97C3E7),
    ("shibuki", 0xBDA4E4),
    ("rin", 0x3B64BA),
    ("nana", 0xD17C85),
    ("riko", 0xAECEA9),
    ("toa", 0x513661),
    ("rang", 0xC29730),
    ("hiyori", 0xF99ABD),
    ("mary", 0xEED06F),
];
/// 멤버의 대표 색(0xRRGGBB). 기본 멤버만 있음
pub fn colour(id: &str) -> Option<u32> {
    COLOURS.iter().find(|c| c.0 == id).map(|c| c.1)
}

/// 상징 로고 그림 키의 머리말
pub const EMBLEM: &str = "emblem:";
/// 상징 로고가 프로그램에 들어 있는 멤버인지. 기본 멤버만 해당
pub fn has_emblem(id: &str) -> bool {
    MEMBERS.iter().any(|m| m.0 == id)
}
/// 그림 키에서 id와 어두운 바탕 여부 분리
pub fn emblem_key(rest: &str) -> Option<(&str, bool)> {
    let (id, tone) = rest.split_once('/')?;
    (safe_id(id) && matches!(tone, "d" | "l")).then_some((id, tone == "d"))
}

pub fn defaults() -> Vec<Member> {
    MEMBERS.iter().map(|m| Member { id: m.0.into(), name: m.1.into(), en: m.2.into(), ja: m.3.into(), channel: m.4.into() }).collect()
}

/// 파일 이름과 주소에 쓰이므로 형식 검사
pub fn safe_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 32 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}
pub fn safe_channel(c: &str) -> bool {
    c.len() == 32 && c.bytes().all(|b| b.is_ascii_hexdigit())
}
impl Member {
    pub fn valid(&self) -> bool {
        safe_id(&self.id) && safe_channel(&self.channel) && !self.name.trim().is_empty()
    }
    /// 언어에 맞는 이름
    pub fn shown(&self, lang: &str) -> &str {
        let pick = |a: &'_ str| !a.trim().is_empty();
        match lang {
            "ko" => &self.name,
            "ja" if pick(&self.ja) => &self.ja,
            _ if pick(&self.en) => &self.en,
            _ => &self.name,
        }
    }
    /// 로고 그림 키
    pub fn picture(&self) -> String {
        format!("{PICTURE}{}/{}", self.id, self.channel)
    }
    /// 상징 로고 그림 키. 흰 로고라 밝은 바탕에서는 어둡게 칠함
    pub fn emblem(&self, dark: bool) -> Option<String> {
        has_emblem(&self.id).then(|| format!("{EMBLEM}{}/{}", self.id, if dark { "d" } else { "l" }))
    }
    /// 방송 주소, 방송이 없으면 채널 주소
    pub fn page(&self, live: bool) -> String {
        format!("https://chzzk.naver.com/{}{}", if live { "live/" } else { "" }, self.channel)
    }
    pub fn status_url(&self) -> String {
        format!("https://api.chzzk.naver.com/polling/v2/channels/{}/live-status", self.channel)
    }
}
/// 로고 그림 키의 접두사
pub const PICTURE: &str = "stella:";
/// 그림 키에서 `id/channel` 분리
pub fn picture_key(rest: &str) -> Option<(&str, &str)> {
    rest.split_once('/').filter(|(id, c)| safe_id(id) && safe_channel(c))
}
pub fn channel_url(channel: &str) -> String {
    format!("https://api.chzzk.naver.com/service/v1/channels/{channel}")
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Live {
    pub open: bool,
    pub title: String,
    pub viewers: u32,
    pub category: String,
}

/// `live-status` 응답 해석, 내용이 없으면 방송 안 함
pub fn live(json: &str) -> Option<Live> {
    let v: Value = serde_json::from_str(json).ok()?;
    if v.get("code")?.as_i64()? != 200 {
        return None;
    }
    let c = &v["content"];
    let text = |k: &str| c.get(k).and_then(Value::as_str).unwrap_or("").trim().to_string();
    Some(Live { open: text("status") == "OPEN", title: text("liveTitle"), viewers: c["concurrentUserCount"].as_u64().unwrap_or(0).min(u32::MAX as u64) as u32, category: text("liveCategoryValue") })
}

/// 채널 정보에서 프로필 그림 주소, https만 허용
pub fn picture(json: &str) -> Option<String> {
    let v: Value = serde_json::from_str(json).ok()?;
    let url = v["content"]["channelImageUrl"].as_str()?;
    url.starts_with("https://").then(|| url.to_string())
}

/// 오늘 일정 한 건
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub title: String,
    /// 시작 시각(분), 정해진 경우만
    pub at: Option<u16>,
    pub note: String,
}
impl Plan {
    /// `20:00 제목`
    pub fn line(&self) -> String {
        match self.at {
            Some(m) => format!("{:02}:{:02} {}", m / 60, m % 60, self.title),
            None => self.title.clone(),
        }
    }
}

/// 한국 시각 기준 날짜
pub fn kst_day(unix: i64) -> (i64, u32, u32) {
    // 1970-01-01부터의 날 수를 연월일로
    let z = (unix + 9 * 3600).div_euclid(86400) + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = ((doy - (153 * mp + 2) / 5 + 1) as u32, if mp < 10 { mp + 3 } else { mp - 9 } as u32);
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// StelLight의 하루 일정 주소
/// 한국 날짜 `from`부터 `to`까지의 일정 주소
pub fn schedule_url(from: (i64, u32, u32), to: (i64, u32, u32)) -> String {
    let d = |d: (i64, u32, u32)| format!("{:04}-{:02}-{:02}", d.0, d.1, d.2);
    format!("https://stellight.fans/api/v1/schedules?startDateTimeAfter={}T00:00:00&startDateTimeBefore={}T23:59:59&size=500&page=0", d(from), d(to))
}

/// 날짜가 붙은 일정 한 건. 캘린더에 놓을 때 씀
#[derive(Clone, Debug, PartialEq)]
pub struct Booked {
    /// 한국어 멤버 이름
    pub name: String,
    /// 한국 날짜
    pub day: (i64, u32, u32),
    pub plan: Plan,
}

/// 일정 응답 해석: 날짜까지
pub fn booked(json: &str) -> Option<Vec<Booked>> {
    let v: Value = serde_json::from_str(json).ok()?;
    let rows = v.get("content").and_then(Value::as_array).or_else(|| v.as_array())?;
    let day = |r: &Value| {
        let d = r.get("startDateTime")?.as_str()?.split('T').next()?;
        let mut p = d.split('-');
        let (y, m, d) = (p.next()?.parse::<i64>().ok()?, p.next()?.parse::<u32>().ok()?, p.next()?.parse::<u32>().ok()?);
        ((1..=12).contains(&m) && (1..=31).contains(&d)).then_some((y, m, d))
    };
    let one = |r: &Value| {
        let (name, plan) = schedule(&serde_json::json!([r]).to_string())?.pop()?;
        Some(Booked { name, day: day(r)?, plan })
    };
    Some(rows.iter().filter_map(one).collect())
}

/// 일정 응답 해석: 한국어 이름과 일정
pub fn schedule(json: &str) -> Option<Vec<(String, Plan)>> {
    let v: Value = serde_json::from_str(json).ok()?;
    let rows = v.get("content").and_then(Value::as_array).or_else(|| v.as_array())?;
    let text = |r: &Value, k: &str| r.get(k).and_then(Value::as_str).unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ");
    let clock = |r: &Value| {
        let t = r.get("startDateTime")?.as_str()?.split('T').nth(1)?;
        let mut p = t.split(':').map(|x| x.parse::<u16>().ok());
        let (h, m) = (p.next()??, p.next()??);
        (h < 24 && m < 60).then_some(h * 60 + m)
    };
    Some(
        rows.iter()
            .map(|r| {
                let fixed = r.get("isFixedTime").and_then(Value::as_bool).unwrap_or(false);
                (text(r, "stellarNameKor"), Plan { title: text(r, "title"), at: clock(r).filter(|_| fixed), note: text(r, "remark") })
            })
            .filter(|(name, p)| !name.is_empty() && !p.title.is_empty())
            .collect(),
    )
}

/// 멤버 id별 일정, 여러 건이면 이른 것
pub fn plans(members: &[Member], rows: &[(String, Plan)]) -> BTreeMap<String, Plan> {
    let mut out: BTreeMap<String, Plan> = BTreeMap::new();
    for (name, p) in rows {
        let Some(m) = members.iter().find(|m| m.name == *name) else { continue };
        match out.get(&m.id) {
            Some(old) if old.at.unwrap_or(0) <= p.at.unwrap_or(0) => {}
            _ => drop(out.insert(m.id.clone(), p.clone())),
        }
    }
    out
}

/// 즐겨찾기 안의 순서, 없으면 맨 뒤
fn rank(favourites: &[String], id: &str) -> usize {
    favourites.iter().position(|f| f == id).unwrap_or(usize::MAX)
}
/// 방송 중인 멤버: 즐겨찾기가 그 순서대로 앞, 다음은 시청자 순
pub fn on_air<'a>(members: &'a [Member], lives: &BTreeMap<String, Live>, favourites: &[String]) -> Vec<&'a Member> {
    let mut v: Vec<_> = members.iter().filter(|m| lives.get(&m.id).is_some_and(|l| l.open)).collect();
    v.sort_by_key(|m| (rank(favourites, &m.id), std::cmp::Reverse(lives[&m.id].viewers)));
    v
}

/// 오늘 쉬는 날인지: 일정 제목으로 판단
pub fn resting(plan: Option<&Plan>) -> bool {
    plan.is_some_and(|p| ["휴방", "休み", "お休み"].iter().any(|w| p.title.contains(w)) || p.title.to_lowercase().contains("day off"))
}

/// 전체 멤버: 방송 중, 즐겨찾기, 나머지, 휴방 순
pub fn listed<'a>(members: &'a [Member], lives: &BTreeMap<String, Live>, favourites: &[String], plans: &BTreeMap<String, Plan>) -> Vec<&'a Member> {
    let mut v = on_air(members, lives, favourites);
    let mut rest: Vec<_> = members.iter().filter(|m| !v.iter().any(|x| x.id == m.id)).collect();
    // 안정 정렬: 같은 묶음 안에서는 원래 순서
    rest.sort_by_key(|m| (resting(plans.get(&m.id)), rank(favourites, &m.id)));
    v.extend(rest);
    v
}

/// 방금 방송을 시작한 멤버, 처음 본 멤버는 제외
pub fn started(was: &BTreeMap<String, Live>, now: &BTreeMap<String, Live>) -> Vec<String> {
    now.iter().filter(|(id, l)| l.open && was.get(*id).is_some_and(|w| !w.open)).map(|(id, _)| id.clone()).collect()
}

/// `2158` → `2,158`
pub fn count(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(open: bool, viewers: u32) -> Live {
        Live { open, viewers, ..Default::default() }
    }
    fn lives(v: &[(&str, bool, u32)]) -> BTreeMap<String, Live> {
        v.iter().map(|x| (x.0.to_string(), at(x.1, x.2))).collect()
    }
    #[test]
    fn the_members_that_come_along_are_sound() {
        let all = defaults();
        assert!(all.iter().all(Member::valid));
        let ids: std::collections::HashSet<_> = all.iter().map(|m| &m.id).collect();
        let channels: std::collections::HashSet<_> = all.iter().map(|m| &m.channel).collect();
        assert_eq!((ids.len(), channels.len()), (all.len(), all.len()));
    }
    #[test]
    fn every_member_that_comes_along_has_a_colour() {
        assert!(defaults().iter().all(|m| colour(&m.id).is_some()));
        assert_eq!((colour("tabi"), colour("nobody")), (Some(0x97C3E7), None));
    }
    #[test]
    fn reads_a_broadcast() {
        let l = live(r#"{"code":200,"message":null,"content":{"liveTitle":" 이번년 마지막 섬 ","status":"OPEN","concurrentUserCount":2158,"liveCategoryValue":"이터널 리턴"}}"#).unwrap();
        assert_eq!(l, Live { open: true, title: "이번년 마지막 섬".into(), viewers: 2158, category: "이터널 리턴".into() });
        assert_eq!(live(r#"{"code":200,"content":{"liveTitle":"x","status":"CLOSE","concurrentUserCount":0}}"#).map(|l| l.open), Some(false));
        assert_eq!(live(r#"{"code":200,"content":null}"#), Some(Live::default()));
        assert_eq!(live(r#"{"code":500,"content":null}"#), None);
        assert_eq!(live("<html>"), None);
    }
    #[test]
    fn a_schedule_keeps_its_day() {
        let json = r#"{"content":[{"stellarNameKor":"아라하시 타비","title":"노래 방송","startDateTime":"2026-12-30T20:00:00","isFixedTime":true},{"stellarNameKor":"아오쿠모 린","title":"휴방","startDateTime":"2026-12-31T00:00:00","isFixedTime":false},{"stellarNameKor":"","title":"x","startDateTime":"2026-12-31T00:00:00"}]}"#;
        let b = booked(json).unwrap();
        assert_eq!(b.len(), 2);
        assert_eq!((b[0].day, b[0].plan.at, b[0].plan.title.as_str()), ((2026, 12, 30), Some(20 * 60), "노래 방송"));
        assert_eq!((b[1].day, b[1].plan.at), ((2026, 12, 31), None));
        assert!(schedule_url((2026, 12, 22), (2027, 1, 28)).contains("After=2026-12-22T00:00:00&startDateTimeBefore=2027-01-28T23:59:59"));
    }
    #[test]
    fn an_emblem_has_a_key_only_when_there_is_one() {
        let all = defaults();
        let m = all.iter().find(|m| m.id == "tabi").unwrap();
        assert_eq!(m.emblem(true).as_deref(), Some("emblem:tabi/d"));
        assert_eq!(emblem_key("tabi/l"), Some(("tabi", false)));
        assert_eq!(emblem_key("../x/d"), None);
        assert_eq!(emblem_key("tabi/x"), None);
        assert!(all.iter().all(|m| has_emblem(&m.id)));
        let mut other = m.clone();
        other.id = "someone".into();
        assert_eq!(other.emblem(true), None);
    }
    #[test]
    fn only_an_encrypted_picture_is_fetched() {
        assert_eq!(picture(r#"{"content":{"channelImageUrl":"https://x.example/a.jpg"}}"#).as_deref(), Some("https://x.example/a.jpg"));
        assert_eq!(picture(r#"{"content":{"channelImageUrl":"http://x.example/a.jpg"}}"#), None);
        assert_eq!(picture(r#"{"content":{"channelImageUrl":null}}"#), None);
        assert_eq!(picture("{}"), None);
    }
    #[test]
    fn nothing_odd_gets_into_a_file_name_or_an_address() {
        let all = defaults();
        let m = all.iter().find(|m| m.id == "tabi").unwrap();
        assert_eq!(picture_key(m.picture().strip_prefix(PICTURE).unwrap()), Some(("tabi", m.channel.as_str())));
        for bad in ["../x/a6c4ddb09cdb160478996007bff35296", "tabi/..", "tabi/a6c4ddb09cdb160478996007bff3529g", "tabi", "/a6c4ddb09cdb160478996007bff35296"] {
            assert_eq!(picture_key(bad), None, "{bad}");
        }
        assert!(m.page(true).ends_with(&format!("/live/{}", m.channel)) && !m.page(false).contains("/live/"));
    }
    #[test]
    fn the_favourite_comes_first_then_the_most_watched() {
        let all = defaults();
        let l = lives(&[("yuni", true, 900), ("tabi", true, 100), ("rin", true, 5000), ("hina", false, 0)]);
        let ids = |v: Vec<&Member>| v.iter().map(|m| m.id.clone()).collect::<Vec<_>>();
        let fav = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(ids(on_air(&all, &l, &fav(&["tabi"]))), ["tabi", "rin", "yuni"]);
        assert_eq!(ids(on_air(&all, &l, &[])), ["rin", "yuni", "tabi"]);
        assert_eq!(ids(on_air(&all, &l, &fav(&["hina"]))), ["rin", "yuni", "tabi"]);
        // 즐겨찾기가 여럿이면 그 순서대로
        assert_eq!(ids(on_air(&all, &l, &fav(&["yuni", "tabi"]))), ["yuni", "tabi", "rin"]);
        let everybody = ids(listed(&all, &l, &fav(&["tabi"]), &BTreeMap::new()));
        assert_eq!(everybody.len(), all.len());
        assert_eq!(everybody[..5], ["tabi", "rin", "yuni", "huya", "hina"]);
    }
    #[test]
    fn whoever_rests_today_goes_to_the_end() {
        let all = defaults();
        let l = lives(&[("rin", true, 10), ("huya", true, 5)]);
        let plan = |t: &str| Plan { title: t.into(), ..Default::default() };
        let plans: BTreeMap<String, Plan> = [("yuni".to_string(), plan("휴방")), ("huya".to_string(), plan("휴방")), ("hina".to_string(), plan("노래 방송"))].into();
        let fav = ["mashiro".to_string(), "yuni".to_string()];
        let ids: Vec<_> = listed(&all, &l, &fav, &plans).iter().map(|m| m.id.clone()).collect();
        // 방송 중이면 휴방이라 적혀 있어도 위, 즐겨찾기는 그다음, 쉬는 즐겨찾기는 맨 아래
        assert_eq!(ids[..4], ["rin", "huya", "mashiro", "hina"]);
        assert_eq!(ids.last().unwrap(), "yuni");
        assert!(resting(Some(&plan("오늘은 휴방입니다"))) && !resting(Some(&plan("저챗"))) && !resting(None));
    }
    #[test]
    fn going_on_air_is_news_only_once_and_not_at_the_start() {
        let off = lives(&[("tabi", false, 0), ("rin", true, 10)]);
        let on = lives(&[("tabi", true, 50), ("rin", true, 20), ("yuni", true, 1)]);
        assert_eq!(started(&off, &on), ["tabi"]);
        assert!(started(&on, &on).is_empty() && started(&BTreeMap::new(), &on).is_empty());
    }
    #[test]
    fn a_name_follows_the_language() {
        let mut m = defaults().into_iter().find(|m| m.id == "tabi").unwrap();
        assert_eq!([m.shown("ko"), m.shown("en"), m.shown("ja")], ["아라하시 타비", "Arahashi Tabi", "荒波子タビ"]);
        m.ja.clear();
        assert_eq!(m.shown("ja"), "Arahashi Tabi");
        m.en.clear();
        assert_eq!([m.shown("ja"), m.shown("en")], ["아라하시 타비"; 2]);
    }
    #[test]
    fn the_day_is_the_one_in_korea() {
        // 2026-12-28 15:00 UTC는 한국에서 29일 0시
        assert_eq!(kst_day(1_798_470_000), (2026, 12, 29));
        assert_eq!(kst_day(1_798_470_000 - 1), (2026, 12, 28));
        assert_eq!(kst_day(0), (1970, 1, 1));
        assert_eq!(kst_day(951_793_200), (2000, 2, 29));
        assert!(schedule_url((2026, 1, 5), (2026, 1, 5)).contains("startDateTimeAfter=2026-01-05T00:00:00&startDateTimeBefore=2026-01-05T23:59:59"));
    }
    #[test]
    fn reads_the_schedule_of_a_day() {
        let json = r#"{"content":[
            {"isFixedTime":false,"remark":"","startDateTime":"2026-12-29T00:00:00","stellarNameKor":"아라하시 타비","title":"방송 예정"},
            {"isFixedTime":true,"remark":"*w. 강지","startDateTime":"2026-12-29T19:30:00","stellarNameKor":"유즈하 리코","title":"저챗 +  합방* 예정 "},
            {"isFixedTime":true,"remark":"","startDateTime":"2026-12-29T22:00:00","stellarNameKor":"유즈하 리코","title":"2부"},
            {"isFixedTime":false,"startDateTime":"2026-12-29T00:00:00","stellarNameKor":"모르는 사람","title":"휴방"},
            {"stellarNameKor":"아오쿠모 린","title":""}]}"#;
        let rows = schedule(json).unwrap();
        assert_eq!(rows.len(), 4);
        let by = plans(&defaults(), &rows);
        assert_eq!(by.len(), 2);
        assert_eq!(by["tabi"].line(), "방송 예정");
        assert_eq!((by["riko"].line().as_str(), by["riko"].note.as_str()), ("19:30 저챗 + 합방* 예정", "*w. 강지"));
        assert_eq!(schedule("[]"), Some(vec![]));
        assert_eq!(schedule("<html>"), None);
    }
    #[test]
    fn viewers_are_counted_in_thousands() {
        assert_eq!([0, 999, 1000, 2158, 1234567].map(count), ["0", "999", "1,000", "2,158", "1,234,567"]);
    }
}
