//! Windows 캘린더(약속 저장소)의 일정 읽기. 읽기만 하고 바꾸지 않음

use windows::core::Result;
use windows::ApplicationModel::Appointments::{AppointmentManager, AppointmentStoreAccessType};
use windows::Foundation::{DateTime, TimeSpan};

const EPOCH: i64 = 11_644_473_600;
const TICKS: i64 = 10_000_000;

pub struct Appointment {
    pub title: String,
    pub place: String,
    /// 유닉스 초(UTC)
    pub start: i64,
    pub seconds: i64,
    pub all_day: bool,
}

/// 느림, 작업 스레드에서 실행. `from`(유닉스 초)부터 `days`일 동안의 일정
pub fn appointments(from: i64, days: i64) -> Result<Vec<Appointment>> {
    let store = AppointmentManager::RequestStoreAsync(AppointmentStoreAccessType::AllCalendarsReadOnly)?.join()?;
    let found = store.FindAppointmentsAsync(DateTime { UniversalTime: (from + EPOCH) * TICKS }, TimeSpan { Duration: days * 86400 * TICKS })?.join()?;
    let mut out = vec![];
    for a in found {
        out.push(Appointment {
            title: a.Subject()?.to_string(),
            place: a.Location().map(|l| l.to_string()).unwrap_or_default(),
            start: a.StartTime()?.UniversalTime / TICKS - EPOCH,
            seconds: a.Duration()?.Duration / TICKS,
            all_day: a.AllDay().unwrap_or(false),
        });
    }
    Ok(out)
}
