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
