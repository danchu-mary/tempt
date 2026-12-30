//! Windows 점프 목록 파일 찾기와 그 안의 바로 가기 위치
//!
//! Smooth 원본에 없는 파일, StellaDesk에서 추가

/// 앱 ID에서 점프 목록 파일 이름: 대문자 UTF-16LE의 CRC-64
pub fn stem(app_id: &str) -> String {
    const POLY: u64 = 0x92C6_4265_D321_39A4;
    let mut c = u64::MAX;
    for unit in app_id.to_uppercase().encode_utf16() {
        for b in unit.to_le_bytes() {
            c ^= b as u64;
            for _ in 0..8 {
                c = (c >> 1) ^ if c & 1 == 1 { POLY } else { 0 };
            }
        }
    }
    format!("{c:x}")
}

/// 바로 가기 머리말: 크기 0x4C와 바로 가기 CLSID
const LINK: [u8; 20] = [0x4C, 0, 0, 0, 0x01, 0x14, 0x02, 0, 0, 0, 0, 0, 0xC0, 0, 0, 0, 0, 0, 0, 0x46];

/// `customDestinations-ms` 안에서 바로 가기가 시작하는 위치
pub fn links(bytes: &[u8]) -> Vec<usize> {
    let mut out = vec![];
    let mut at = 0;
    while at + LINK.len() <= bytes.len() {
        if bytes[at..at + LINK.len()] == LINK {
            out.push(at);
            at += LINK.len();
        } else {
            at += 1;
        }
    }
    out
}

/// 모든 앱 목록에서 앱이 들어갈 묶음의 글자: 숫자와 기호는 `#`, 영문은 대문자, 한글은 첫 자음
pub fn letter(name: &str) -> char {
    const FIRST: [char; 19] = ['ㄱ', 'ㄱ', 'ㄴ', 'ㄷ', 'ㄷ', 'ㄹ', 'ㅁ', 'ㅂ', 'ㅂ', 'ㅅ', 'ㅅ', 'ㅇ', 'ㅈ', 'ㅈ', 'ㅊ', 'ㅋ', 'ㅌ', 'ㅍ', 'ㅎ'];
    match name.trim_start().chars().next() {
        Some(c) if c.is_ascii_alphabetic() => c.to_ascii_uppercase(),
        Some(c @ '가'..='힣') => FIRST[(c as usize - 0xAC00) / 588],
        Some(c) if c.is_alphabetic() => c.to_uppercase().next().unwrap_or(c),
        _ => '#',
    }
}
/// 묶음의 순서: `#`, A부터 Z, 한글, 그 밖의 글자
pub fn letter_rank(c: char) -> (u8, char) {
    (
        match c {
            '#' => 0,
            'A'..='Z' => 1,
            'ㄱ'..='ㅎ' => 2,
            _ => 3,
        },
        c,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn apps_are_filed_under_their_first_letter() {
        assert_eq!(["edge", "Zoom", "7-Zip", "카카오톡", "까치", "한글", " 메모장", "Über", ""].map(letter), ['E', 'Z', '#', 'ㅋ', 'ㄱ', 'ㅎ', 'ㅁ', 'Ü', '#']);
        let mut v = ['ㄱ', 'B', '#', 'Ü', 'A', 'ㅎ'];
        v.sort_by_key(|c| letter_rank(*c));
        assert_eq!(v, ['#', 'A', 'B', 'ㄱ', 'ㅎ', 'Ü']);
    }
    #[test]
    fn the_file_is_named_as_windows_names_it() {
        assert_eq!(stem("Microsoft.Windows.Explorer"), "f01b4d95cf55d32a");
        assert_eq!(stem(r"{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\notepad.exe"), "9b9cdc69c1c24e2b");
        assert_eq!(stem("Chrome"), "5d696d521de238c3");
        assert_eq!(stem("chrome"), stem("CHROME"));
    }
    #[test]
    fn shortcuts_are_found_where_they_start() {
        let mut b = vec![7u8; 30];
        b.extend(LINK);
        b.extend([1, 2, 3]);
        b.extend(LINK);
        assert_eq!(links(&b), [30, 53]);
        assert!(links(&LINK[..19]).is_empty() && links(&[]).is_empty());
    }
}
