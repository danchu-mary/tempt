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

/// 멤버 상징 로고: id와 스텔라리움 CDN의 경로. 2026-12-29 stellarium.kr 기준. 그림은 저장소에 넣지 않고 받아서 씀
const EMBLEMS: &[(&str, &str)] = &[
    ("yuni", "covers/3e/68/3e68b7463f168787adb8ac9338b88466b1e29abaeb655840defcc1a2032ad9c2.png"),
    ("huya", "covers/c2/2c/c22c6afa6970e3ce68ec59cbda159ea93626406cf32908c83bc60f3438290c4e.png"),
    ("hina", "covers/fb/77/fb773da8ba3f41f1da43e17d6aca30d3f56fc6ef4d4827c0914e2ec69bffac67.png"),
    ("mashiro", "covers/08/9c/089cb415908e7d396981f18c5beae0a999e12daa4697308f0f44d70c63330c4a.png"),
    ("lize", "covers/31/0c/310c362b9152a45620f45d37fc5d2f8948fda8ce0f96d94d30ba3abeec07fc8b.png"),
    ("tabi", "covers/fc/f8/fcf84f4412c53ef568c67d436a0354d98c0daab62f5d00e15094b4c9819cfcb2.png"),
    ("shibuki", "covers/19/99/1999c3f4dea606728a3700f8d89a3370c90f99ab04977fcd76f8233bd97a656d.png"),
    ("rin", "covers/cb/c0/cbc06f2e047975674305997b3d9d1bb4e8f1253e6ce7c9bf0fa329020789a8cf.png"),
    ("nana", "covers/9b/1f/9b1fb15d3b99d5dc78f191755344842f65018109190a30e758ec468d5bb7a303.png"),
    ("riko", "covers/dc/cb/dccb36c1c5c38112e5fc629de789d6edfe63401b239c5df0354d0d607ba7c6c3.png"),
    ("toa", "avatars/c5/7f/c57fd1f2a1b989d11969edf3fb39a2a4e7554fe3e34242fe9384e10ec65b5246.webp"),
    ("rang", "avatars/b2/e1/b2e12c02b213cc1659819643759fb753e14b9fde353ec7d42bf4fb5d59e7a056.webp"),
    ("hiyori", "avatars/5d/39/5d3907cd997e3bed1ea23ac283610f9a271bd3b698d62d50b32700cd945fe1d8.webp"),
    ("mary", "avatars/c7/7d/c77d0c6d18eecbd74f7b5e958e4c56441dc0c1209ed144467e27819de243c372.webp"),
];
const CDN: &str = "https://cdn.stellarium.kr/f/";
/// 상징 로고 그림 키의 머리말
pub const EMBLEM: &str = "emblem:";
pub fn emblem_url(id: &str) -> Option<String> {
    EMBLEMS.iter().find(|e| e.0 == id).map(|e| format!("{CDN}{}", e.1))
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
        emblem_url(&self.id).map(|_| format!("{EMBLEM}{}/{}", self.id, if dark { "d" } else { "l" }))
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
pub fn schedule_url(day: (i64, u32, u32)) -> String {
    let d = format!("{:04}-{:02}-{:02}", day.0, day.1, day.2);
    format!("https://stellight.fans/api/v1/schedules?startDateTimeAfter={d}T00:00:00&startDateTimeBefore={d}T23:59:59&size=200&page=0")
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

/// 방송 중인 멤버: 먼저 보일 멤버가 앞, 다음은 시청자 순
pub fn on_air<'a>(members: &'a [Member], lives: &BTreeMap<String, Live>, favourite: &str) -> Vec<&'a Member> {
    let mut v: Vec<_> = members.iter().filter(|m| lives.get(&m.id).is_some_and(|l| l.open)).collect();
    v.sort_by_key(|m| (m.id != favourite, std::cmp::Reverse(lives[&m.id].viewers)));
    v
}

/// 전체 멤버, 방송 중인 멤버 먼저
pub fn listed<'a>(members: &'a [Member], lives: &BTreeMap<String, Live>, favourite: &str) -> Vec<&'a Member> {
    let mut v = on_air(members, lives, favourite);
    let rest: Vec<_> = members.iter().filter(|m| !v.iter().any(|x| x.id == m.id)).collect();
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
    fn reads_a_broadcast() {
        let l = live(r#"{"code":200,"message":null,"content":{"liveTitle":" 이번년 마지막 섬 ","status":"OPEN","concurrentUserCount":2158,"liveCategoryValue":"이터널 리턴"}}"#).unwrap();
        assert_eq!(l, Live { open: true, title: "이번년 마지막 섬".into(), viewers: 2158, category: "이터널 리턴".into() });
        assert_eq!(live(r#"{"code":200,"content":{"liveTitle":"x","status":"CLOSE","concurrentUserCount":0}}"#).map(|l| l.open), Some(false));
        assert_eq!(live(r#"{"code":200,"content":null}"#), Some(Live::default()));
        assert_eq!(live(r#"{"code":500,"content":null}"#), None);
        assert_eq!(live("<html>"), None);
    }
    #[test]
    fn an_emblem_has_a_key_only_when_there_is_one() {
        let all = defaults();
        let m = all.iter().find(|m| m.id == "tabi").unwrap();
        assert_eq!(m.emblem(true).as_deref(), Some("emblem:tabi/d"));
        assert_eq!(emblem_key("tabi/l"), Some(("tabi", false)));
        assert_eq!(emblem_key("../x/d"), None);
        assert_eq!(emblem_key("tabi/x"), None);
        // 기본 멤버는 모두 로고가 있음
        assert!(all.iter().all(|m| emblem_url(&m.id).is_some_and(|u| u.starts_with("https://cdn.stellarium.kr/f/"))));
        assert_eq!(EMBLEMS.len(), all.len());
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
        assert_eq!(ids(on_air(&all, &l, "tabi")), ["tabi", "rin", "yuni"]);
        assert_eq!(ids(on_air(&all, &l, "")), ["rin", "yuni", "tabi"]);
        assert_eq!(ids(on_air(&all, &l, "hina")), ["rin", "yuni", "tabi"]);
        let everybody = ids(listed(&all, &l, "tabi"));
        assert_eq!(everybody.len(), all.len());
        assert_eq!(everybody[..5], ["tabi", "rin", "yuni", "huya", "hina"]);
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
        assert!(schedule_url((2026, 1, 5)).contains("startDateTimeAfter=2026-01-05T00:00:00&startDateTimeBefore=2026-01-05T23:59:59"));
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
