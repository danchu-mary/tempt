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

/// 느림, 작업 스레드에서 실행. 멤버 상징 로고, 주 1회 갱신
pub fn emblem(rest: &str) -> Option<Pixels> {
    let (id, dark) = stella::emblem_key(rest)?;
    let url = stella::emblem_url(id)?;
    let dir = data_dir().join("stella");
    let copy = dir.join(format!("{id}.emblem"));
    let kept = || std::fs::read(&copy).ok().and_then(|b| image::decode(&b, SIDE).ok());
    let fresh = copy.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|d| d.as_secs() < KEPT);
    let fetched = || {
        let bytes = web::fetch(&url, LARGEST, |_| {}).ok()?;
        let p = image::decode(&bytes, SIDE).ok()?;
        let _ = std::fs::create_dir_all(&dir);
        let _ = smooth_core::store::write_atomic(&copy, &bytes);
        Some(p)
    };
    let mut p = square(kept().filter(|_| fresh).or_else(fetched).or_else(kept)?);
    if !dark {
        // 밝은 바탕: 모양(알파)만 남기고 어두운 색으로
        for [b, g, r, a] in p.bgra.as_chunks_mut::<4>().0 {
            let a = *a as u32;
            (*b, *g, *r) = ((40 * a / 255) as u8, (30 * a / 255) as u8, (28 * a / 255) as u8);
        }
    }
    Some(p)
}

/// 가로세로가 다른 그림을 투명한 정사각형 가운데에 놓음
fn square(p: Pixels) -> Pixels {
    let side = p.w.max(p.h);
    if p.w == p.h || p.bgra.len() != (p.w * p.h * 4) as usize {
        return p;
    }
    let (x, y) = (((side - p.w) / 2) as usize, ((side - p.h) / 2) as usize);
    let mut bgra = vec![0; (side * side * 4) as usize];
    for (row, line) in p.bgra.chunks(p.w as usize * 4).enumerate() {
        let at = ((y + row) * side as usize + x) * 4;
        bgra[at..at + line.len()].copy_from_slice(line);
    }
    Pixels { w: side, h: side, bgra }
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
