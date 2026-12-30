# StellaDesk

Smooth 소스코드 기반 스텔라이브(StelLive) 팬을 위한 Windows 11 작업 표시줄입니다.

> [!IMPORTANT]
> **비공식 팬 프로젝트입니다.** 스텔라이브 및 소속 멤버, 네이버 치지직과 아무 관련이 없으며 승인이나 후원을 받지 않았습니다.
> 멤버 이름과 로고, 채널 이미지에 대한 권리는 스텔라이브 및 각 권리자에게 있습니다.

> [!TIP]
> 실제 윈도우에서 오래 실행해보지 않았으며, 일부 문제가 발생할 수 있습니다.
> 사용에 대한 책임은 사용자에게 있으며, 오류 또는 문제 발생 시 [이슈 탭](https://github.com/tabiluv/stella_desk/issues) 또는 [contact@stellarium](mailto:contact@stellarium.kr)로 제보하여 주십시오.

## 오픈소스 이용 고지 : Smooth

StellaDesk는 [Smooth](https://github.com/fursonek/smooth) 0.6.0(커밋 `f8599a8`, 2026-12-28)을 스텔라이브 용으로 수정한 버전입니다.
내부 디자인 및 디자인 가이드라인은 Smooth 및 Smooth 제작자의 소유이며, 그 설명은 [Smooth의 README](https://github.com/fursonek/smooth#readme)와
[docs/DESIGN.md](docs/DESIGN.md)에 있습니다.
무엇을 변경하였는지에 대해서는 [NOTICE.md](NOTICE.md)에 적어 두었습니다.

## 받기

[릴리스 페이지](https://github.com/tabiluv/stella_desk/releases/latest)에서 `StellaDesk-Setup.exe`를 받아 실행하세요. Windows 11 x64용입니다.

1. 설치 프로그램이 프로그램 폴더에 복사하고 시작 메뉴에 바로 가기를 만듭니다. 관리자 권한은 필요 없습니다.
2. 처음 실행하면 언어, 스텔라, 모양, 작업 표시줄 대체 여부를 차례로 묻습니다.
3. 새 버전이 나오면 프로그램이 알려 주며, *설정 → 정보*에서 업데이트할 수 있습니다.
4. 제거는 Windows의 *설정 → 앱 → 설치된 앱*에서 합니다.

설치하지 않고 써 보려면 같은 페이지의 `stelladesk.exe`를 받으세요. 파일 하나로 실행되며, `stelladesk.exe --install`은 설치 프로그램과 같은 일을 합니다.

서명되지 않은 프로그램이라 처음 실행할 때 Windows가 경고를 띄울 수 있습니다. *추가 정보 → 실행*을 누르세요.
받은 파일은 릴리스에 함께 있는 `SHA256SUMS.txt`와 비교해 확인할 수 있습니다.

```
certutil -hashfile StellaDesk-Setup.exe SHA256
```

```
stelladesk.exe --try        Windows 작업 표시줄 옆에서 실행, 키를 가져가지 않음
stelladesk.exe              실제로 작업 표시줄을 대신함
stelladesk.exe --install    프로그램 폴더에 복사하고 바로 가기를 만듦
stelladesk.exe --restore    Windows 작업 표시줄 되돌리기
stelladesk.exe --quit       종료
stelladesk.exe --uninstall  제거
```

StellaDesk가 꺼지면 Windows 작업 표시줄이 자동으로 돌아옵니다. 돌아오지 않으면 `stelladesk --restore`를 실행하세요.
Smooth와 함께 설치할 수 있지만 동시에 실행하지는 마세요. 충돌이 발생할 확률이 크며 둘 다 작업 표시줄을 숨깁니다.

### 직접 빌드

[Rust](https://rustup.rs)와 Visual Studio C++ 빌드 도구가 필요합니다. Windows 11 x64에서 실행하세요.

```
cargo build --release -p smooth-shell
target\release\stelladesk.exe --try
```

## 개인 정보

계정이 필요하지 않으며, 사용 기록을 수집하지 않습니다.
네트워크 요청은 아래가 전부이며 모두 끌 수 있습니다.

| | |
|---|---|
| 방송 여부 | 1분마다 스텔라별로 치지직(`api.chzzk.naver.com`)의 공개 주소를 읽습니다. 로그인하지 않으며 채널 주소만 보냅니다. *설정 → 스텔라이브*에서 끕니다. |
| 프로필 사진 | 기본 스텔라 14명의 프로필과 로고는 프로그램에 들어 있어 불러오지 않습니다. 직접 추가한 멤버만 1주일 간격으로 치지직에서 불러와 `%LOCALAPPDATA%\StellaDesk\stella`에 둡니다. |
| 일정 | 30분마다 StelLight(`stellight.fans`)의 공개 주소에서 일주일 전부터 한 달 뒤까지의 일정을 읽습니다. 날짜만 보냅니다. *설정 → 날씨 및 캘린더*에서 끕니다. |
| Windows 캘린더 | 이 PC에서 읽기만 하며 어디에도 보내지 않습니다. *설정 → 날씨 및 캘린더*에서 끕니다. |
| 새 버전 | 하루에 몇 번 GitHub에서 이 저장소의 새 릴리스를 확인합니다. *설정 → 정보*에서 끕니다. |
| 연관 검색어 | 시작 메뉴 검색에 두 글자 이상 입력하면 그 글자를 고른 검색 엔진에 보내 연관 검색어를 받습니다. *설정 → 검색*에서 끕니다. |
| 날씨 | 도시를 고른 경우에만 Open-Meteo에서 불러옵니다. 기본은 서울입니다. |

치지직과 StelLight의 주소는 공식 문서가 없는 공개 API입니다.
API 변경 시 방송이나 일정 표시가 멈출 수 있습니다.

## 라이선스

StellaDesk는 [GNU GPL 버전 3](LICENSE)으로 배포하는 자유 소프트웨어입니다. 
원본인 Smooth가 GPL-3.0 라이선스로 배포되었으므로, StellaDesk도 같은 라이선스로 배포됩니다.
`crates/motion`, `crates/shapes`, `crates/compose`는 원본 그대로 MIT 또는 Apache-2.0입니다. 원저작자와 변경 내용은 [NOTICE.md](NOTICE.md)에 있습니다.

이 라이선스는 코드에만 적용됩니다. 스텔라의 이름·로고·캐릭터에 대한 권리는 스텔라이브 및 각 권리자에게 있으며, 프로그램에 들어 있는 로고 14개도 이 라이선스로 허락되는 것이 아닙니다.
다시 배포하거나 스크린샷을 올릴 때는 스텔라이브의 2차 창작 관련 안내를 직접 확인하세요.

날씨 데이터는 [Open-Meteo](https://open-meteo.com)에서 제공하며 CC BY 4.0을 따릅니다.
