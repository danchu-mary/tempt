//! 앱의 점프 목록: 앱이 정한 작업과 최근에 연 항목
//!
//! Smooth 원본에 없는 파일, StellaDesk에서 추가
use crate::util::{take, text};
use windows::core::*;
use windows::Win32::Storage::EnhancedStorage::PKEY_Title;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::Common::IObjectArray;
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::Shell::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Jump {
    pub title: String,
    /// 실행할 프로그램이나 열 파일
    pub target: String,
    pub args: String,
    /// 최근에 연 항목인지, 아니면 앱이 정한 작업
    pub recent: bool,
}

/// 메뉴에 놓을 만큼만
const MOST: usize = 6;

/// 빠름: 작은 파일 하나를 읽고 셸에 한 번 물음
pub fn list(app_id: &str) -> Vec<Jump> {
    if app_id.is_empty() {
        return vec![];
    }
    let mut v = tasks(app_id);
    v.extend(recent(app_id));
    v
}

/// `@파일,-번호` 꼴의 이름을 글자로
fn named(s: String) -> String {
    if !s.starts_with('@') {
        return s;
    }
    let mut b = [0u16; 512];
    match unsafe { SHLoadIndirectString(&HSTRING::from(&s), &mut b, None) } {
        Ok(()) => text(&b),
        Err(_) => String::new(),
    }
}

fn read(l: &IShellLinkW) -> Option<Jump> {
    unsafe {
        let mut path = [0u16; 1024];
        l.GetPath(&mut path, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32).ok()?;
        let target = text(&path);
        let mut a = [0u16; 2048];
        let _ = l.GetArguments(&mut a);
        let title = l.cast::<IPropertyStore>().ok().and_then(|s| s.GetValue(&PKEY_Title).ok()).map(|v| named(v.to_string())).filter(|t| !t.is_empty());
        let title = title.or_else(|| {
            let mut d = [0u16; 512];
            l.GetDescription(&mut d).ok().map(|_| named(text(&d))).filter(|t| !t.is_empty())
        })?;
        (!target.is_empty()).then(|| Jump { title, target, args: text(&a), recent: false })
    }
}

/// 앱이 정한 작업. `CustomDestinations`의 파일에 바로 가기가 이어져 있음
fn tasks(app_id: &str) -> Vec<Jump> {
    let Some(base) = std::env::var_os("APPDATA") else { return vec![] };
    let file = std::path::Path::new(&base).join(r"Microsoft\Windows\Recent\CustomDestinations").join(format!("{}.customDestinations-ms", smooth_core::jump::stem(app_id)));
    // 점프 목록은 작음. 이상하게 큰 파일은 읽지 않음
    let Some(bytes) = std::fs::metadata(&file).ok().filter(|m| m.len() < 4 << 20).and_then(|_| std::fs::read(&file).ok()) else { return vec![] };
    let mut out: Vec<Jump> = vec![];
    for at in smooth_core::jump::links(&bytes) {
        let one = || unsafe {
            let stream = SHCreateMemStream(Some(&bytes[at..]))?;
            let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
            l.cast::<IPersistStream>().ok()?.Load(&stream).ok()?;
            read(&l)
        };
        if let Some(j) = one().filter(|j| !out.contains(j)) {
            out.push(j);
        }
        if out.len() == MOST {
            break;
        }
    }
    out
}

/// 그 앱으로 최근에 연 파일
fn recent(app_id: &str) -> Vec<Jump> {
    let all = || unsafe {
        let d: IApplicationDocumentLists = CoCreateInstance(&ApplicationDocumentLists, None, CLSCTX_INPROC_SERVER).ok()?;
        d.SetAppID(&HSTRING::from(app_id)).ok()?;
        let list: IObjectArray = d.GetList(ADLT_RECENT, MOST as u32).ok()?;
        let mut out = vec![];
        for i in 0..list.GetCount().ok()?.min(MOST as u32) {
            if let Ok(item) = list.GetAt::<IShellItem>(i) {
                let path = item.GetDisplayName(SIGDN_FILESYSPATH).map(take).unwrap_or_default();
                let title = item.GetDisplayName(SIGDN_NORMALDISPLAY).map(take).unwrap_or_default();
                if !path.is_empty() && !title.is_empty() {
                    out.push(Jump { title, target: path, args: String::new(), recent: true });
                }
            } else if let Some(mut j) = list.GetAt::<IShellLinkW>(i).ok().and_then(|l| read(&l)) {
                j.recent = true;
                out.push(j);
            }
        }
        Some(out)
    };
    all().unwrap_or_default()
}
