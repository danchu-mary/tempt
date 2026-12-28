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
    pub name: String,
    /// 치지직 채널, 16진수 32자
    pub channel: String,
}

/// 기본 멤버, 채널은 2026-12-28 치지직 기준
const MEMBERS: &[(&str, &str, &str)] = &[
    ("yuni", "아야츠노 유니", "45e71a76e949e16a34764deb962f9d9f"),
    ("hina", "시라유키 히나", "b044e3a3b9259246bc92e863e7d3f3b8"),
    ("mashiro", "네네코 마시로", "4515b179f86b67b4981e16190817c580"),
    ("lize", "아카네 리제", "4325b1d5bbc321fad3042306646e2e50"),
    ("tabi", "아라하시 타비", "a6c4ddb09cdb160478996007bff35296"),
    ("shibuki", "텐코 시부키", "64d76089fba26b180d9c9e48a32600d9"),
    ("rin", "아오쿠모 린", "516937b5f85cbf2249ce31b0ad046b0f"),
    ("nana", "하나코 나나", "4d812b586ff63f8a2946e64fa860bbf5"),
    ("riko", "유즈하 리코", "8fd39bb8de623317de90654718638b10"),
];

pub fn defaults() -> Vec<Member> {
    MEMBERS.iter().map(|m| Member { id: m.0.into(), name: m.1.into(), channel: m.2.into() }).collect()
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
    /// 로고 그림 키
    pub fn picture(&self) -> String {
        format!("{PICTURE}{}/{}", self.id, self.channel)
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

/// 방송 중인 멤버: 최애 먼저, 다음은 시청자 순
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
    fn only_an_encrypted_picture_is_fetched() {
        assert_eq!(picture(r#"{"content":{"channelImageUrl":"https://x.example/a.jpg"}}"#).as_deref(), Some("https://x.example/a.jpg"));
        assert_eq!(picture(r#"{"content":{"channelImageUrl":"http://x.example/a.jpg"}}"#), None);
        assert_eq!(picture(r#"{"content":{"channelImageUrl":null}}"#), None);
        assert_eq!(picture("{}"), None);
    }
    #[test]
    fn nothing_odd_gets_into_a_file_name_or_an_address() {
        let m = &defaults()[4];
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
        assert_eq!(everybody[..4], ["tabi", "rin", "yuni", "hina"]);
    }
    #[test]
    fn going_on_air_is_news_only_once_and_not_at_the_start() {
        let off = lives(&[("tabi", false, 0), ("rin", true, 10)]);
        let on = lives(&[("tabi", true, 50), ("rin", true, 20), ("yuni", true, 1)]);
        assert_eq!(started(&off, &on), ["tabi"]);
        assert!(started(&on, &on).is_empty() && started(&BTreeMap::new(), &on).is_empty());
    }
    #[test]
    fn viewers_are_counted_in_thousands() {
        assert_eq!([0, 999, 1000, 2158, 1234567].map(count), ["0", "999", "1,000", "2,158", "1,234,567"]);
    }
}
