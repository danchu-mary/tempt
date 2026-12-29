//! 스텔라이브 멤버 로고 불러오기
//!
//! Smooth 원본에 없는 파일, StellaDesk에서 추가
use smooth_core::stella;
use smooth_platform::image::{self, Pixels};
use smooth_platform::util::data_dir;
use smooth_platform::web;

/// 로고의 긴 변 최대 픽셀
const SIDE: u32 = 192;
/// 채널 그림 보관 기간(초)
const KEPT: u64 = 7 * 24 * 3600;
const LARGEST: usize = 4 << 20;

/// 느림, 작업 스레드에서 실행. 치지직 채널 그림을 씀
pub fn picture(rest: &str) -> Option<Pixels> {
    let (_, channel) = stella::picture_key(rest)?;
    of_channel(channel)
}

/// 프로그램에 들어 있는 멤버 상징 로고. 인터넷 없이도 나옴
fn bundled(id: &str) -> Option<&'static [u8]> {
    Some(match id {
        "yuni" => include_bytes!("../res/emblems/yuni.png"),
        "huya" => include_bytes!("../res/emblems/huya.png"),
        "hina" => include_bytes!("../res/emblems/hina.png"),
        "mashiro" => include_bytes!("../res/emblems/mashiro.png"),
        "lize" => include_bytes!("../res/emblems/lize.png"),
        "tabi" => include_bytes!("../res/emblems/tabi.png"),
        "shibuki" => include_bytes!("../res/emblems/shibuki.png"),
        "rin" => include_bytes!("../res/emblems/rin.png"),
        "nana" => include_bytes!("../res/emblems/nana.png"),
        "riko" => include_bytes!("../res/emblems/riko.png"),
        "toa" => include_bytes!("../res/emblems/toa.png"),
        "rang" => include_bytes!("../res/emblems/rang.png"),
        "hiyori" => include_bytes!("../res/emblems/hiyori.png"),
        "mary" => include_bytes!("../res/emblems/mary.png"),
        _ => return None,
    })
}
/// 멤버 상징 로고. 흰 로고라 밝은 바탕에서는 어둡게 칠함
pub fn emblem(rest: &str) -> Option<Pixels> {
    let (id, dark) = stella::emblem_key(rest)?;
    let mut p = image::decode(bundled(id)?, SIDE).ok()?;
    if !dark {
        // 모양(알파)만 남기고 어두운 색으로
        for [b, g, r, a] in p.bgra.as_chunks_mut::<4>().0 {
            let a = *a as u32;
            (*b, *g, *r) = ((40 * a / 255) as u8, (30 * a / 255) as u8, (28 * a / 255) as u8);
        }
    }
    Some(p)
}

/// 치지직 채널 그림, 주 1회 갱신. 실패하면 보관본 사용
fn of_channel(channel: &str) -> Option<Pixels> {
    let dir = data_dir().join("stella");
    let copy = dir.join(format!("{channel}.img"));
    let kept = || std::fs::read(&copy).ok().and_then(|b| image::decode(&b, SIDE).ok());
    let fresh = copy.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|d| d.as_secs() < KEPT);
    if let Some(p) = kept().filter(|_| fresh) {
        return Some(p);
    }
    let fetched = || {
        let url = stella::picture(&web::get(&stella::channel_url(channel)).ok()?)?;
        let bytes = web::fetch(&url, LARGEST, |_| {}).ok()?;
        let p = image::decode(&bytes, SIDE).ok()?;
        let _ = std::fs::create_dir_all(&dir);
        let _ = smooth_core::store::write_atomic(&copy, &bytes);
        Some(p)
    };
    fetched().or_else(kept)
}
