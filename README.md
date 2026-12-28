# StellaDesk

스텔라이브(StelLive) 팬을 위한 Windows 11 작업 표시줄입니다. 최애 멤버의 로고가 막대 왼쪽에 놓이고, 가운데 알약이 지금 방송 중인 멤버를 알려 줍니다.

```
(로고)  [ 시작 · 앱 아이콘 … ]  [ 방송 위젯 ]  [ 날씨 · 네트워크 · 소리 · 날짜 · 시계 ]
```

> **비공식 팬 프로젝트입니다.** 스텔라이브 및 소속 멤버, 네이버 치지직과 아무 관련이 없으며 승인이나 후원을 받지 않았습니다.
> 멤버 이름과 로고, 채널 이미지에 대한 권리는 각 권리자에게 있습니다.

> **상태: 0.1, 아직 실제 Windows에서 돌려 보지 않았습니다.** 코드는 Windows 대상으로 컴파일 검사를 통과했고 로직 테스트도 통과했지만,
> 화면에 그려진 모습은 확인하지 못했습니다. 처음에는 반드시 `stelladesk --try`로 실행하세요. 기존 작업 표시줄을 건드리지 않습니다.

## Smooth를 바탕으로 만들었습니다

StellaDesk는 [Smooth](https://github.com/fursonek/smooth) 0.6.0(커밋 `f8599a8`, 2026-12-28)을 고친 것입니다. 유리 질감의 막대, 시작 메뉴,
Alt+Tab, 빠른 설정, 홈 패널, 클립보드 목록 같은 기능은 모두 Smooth의 것이고, 그 설명은 [Smooth의 README](https://github.com/fursonek/smooth#readme)와
[docs/DESIGN.md](docs/DESIGN.md)에 있습니다. 무엇을 바꿨는지는 [NOTICE.md](NOTICE.md)에 적어 두었습니다.

## 추가된 것

**로고 원형.** 막대 맨 왼쪽의 둥근 섬에 최애 멤버의 로고가 뜹니다. 최애가 방송 중이면 빨간 점이 붙습니다. 누르면 멤버 목록이 열립니다.

**방송 위젯.** 가운데 알약이 방송 중인 멤버의 로고, 이름, 방송 제목, 시청자 수를 보여 줍니다. 여러 명이 방송 중이면 최애가 먼저, 그다음은
시청자가 많은 순서이고 나머지는 `+2`처럼 표시됩니다. 알림, 음량, 타이머, 스크린샷처럼 잠깐 알려야 할 것이 있으면 그것이 먼저 나오고 곧 돌아옵니다.
누군가 방송을 시작하면 알약이 알려 주고, 누르면 방송이 열립니다.

**멤버 목록.** 로고나 방송 위젯을 누르면 열립니다. 방송 중인 멤버가 위에 오고, 줄을 누르면 치지직 방송(방송이 없으면 채널)이 브라우저에서 열립니다.
오른쪽 별을 누르면 그 멤버가 최애가 됩니다.

**최애 색상.** 강조 색상을 최애의 로고에서 가져옵니다. *설정 → 날씨 및 계정 → StelLive*에서 끌 수 있습니다.

기본 막대는 위의 네 섬뿐입니다. 메모리·프로세서·디스크 같은 Smooth의 다른 섬은 *설정 → 바 → 섬*에서 켤 수 있습니다.

## 로고

저작권 때문에 저장소와 실행 파일에는 로고가 들어 있지 않습니다. 기본으로는 각 멤버가 치지직 채널에 올려 둔 프로필 이미지를 받아서 씁니다(일주일에 한 번).

공식 로고를 쓰고 싶다면 직접 구한 이미지를 아래 폴더에 멤버 `id`와 같은 이름으로 넣으세요. `png`, `jpg`, `webp`, `ico`, `bmp`를 읽습니다.
정사각형이 가장 잘 맞고, 둥글게 잘려서 보입니다. 넣은 뒤에는 StellaDesk를 다시 시작하세요.

```
%LOCALAPPDATA%\StellaDesk\logos\tabi.png
```

| id | 멤버 | | id | 멤버 |
|---|---|---|---|---|
| `yuni` | 아야츠노 유니 | | `shibuki` | 텐코 시부키 |
| `hina` | 시라유키 히나 | | `rin` | 아오쿠모 린 |
| `mashiro` | 네네코 마시로 | | `nana` | 하나코 나나 |
| `lize` | 아카네 리제 | | `riko` | 유즈하 리코 |
| `tabi` | 아라하시 타비 | | | |

채널 주소는 2026-12-28에 치지직 검색으로 확인한 것입니다. 멤버가 바뀌거나 다른 스트리머를 넣고 싶으면 `%LOCALAPPDATA%\StellaDesk\config.toml`에
직접 적으면 됩니다. 하나라도 적으면 기본 목록 대신 적은 목록만 씁니다.

```toml
[stella]
oshi = "tabi"        # 최애의 id, 비우면 별 모양
live = true          # 방송 여부 확인
notify = true        # 방송 시작 알림
over_music = true    # 음악이 재생 중이어도 방송을 먼저 표시
accent = true        # 최애 로고에서 강조 색상 가져오기

[[stella.members]]
id = "tabi"                                    # 영문·숫자·-·_ 만
name = "아라하시 타비"
channel = "a6c4ddb09cdb160478996007bff35296"   # chzzk.naver.com/ 뒤의 32자
```

## 받기

아직 배포판이 없습니다. 직접 빌드하거나, 이 저장소의 GitHub Actions `ci` 작업이 올려 두는 `stelladesk-x64` 파일을 받으세요.

빌드에는 [Rust](https://rustup.rs)와 Visual Studio C++ 빌드 도구가 필요합니다. Windows 11 x64에서:

```
cargo build --release -p smooth-shell
target\release\stelladesk.exe --try
```

```
stelladesk.exe --try        Windows 작업 표시줄 옆에서 실행, 키를 가져가지 않음
stelladesk.exe              실제로 작업 표시줄을 대신함
stelladesk.exe --install    프로그램 폴더에 복사하고 바로 가기를 만듦
stelladesk.exe --restore    Windows 작업 표시줄 되돌리기
stelladesk.exe --quit       종료
stelladesk.exe --uninstall  제거
```

StellaDesk가 꺼지거나 죽으면 작은 보조 프로세스가 Windows 작업 표시줄을 되돌립니다. 그래도 안 돌아오면 `stelladesk --restore`를 실행하세요.
Smooth와는 설정 폴더, 설치 위치, 창 이름이 달라서 둘을 같이 설치해도 서로 건드리지 않습니다. 다만 동시에 실행하지는 마세요. 둘 다 작업 표시줄을 숨깁니다.

## 개인 정보

계정도 원격 측정도 없습니다. 네트워크로 나가는 것은 다음뿐이고, 모두 끌 수 있습니다.

| | |
|---|---|
| 방송 여부 | 1분에 한 번, 멤버마다 치지직(`api.chzzk.naver.com`)의 공개 주소를 읽습니다. 로그인하지 않으며 보내는 것은 채널 주소뿐입니다. *StelLive → 캡슐에 방송 표시*로 끕니다. |
| 로고 | 멤버마다 일주일에 한 번 치지직에서 채널 이미지를 받아 `%LOCALAPPDATA%\StellaDesk\stella`에 둡니다. `logos`에 직접 넣은 멤버는 받지 않습니다. |
| 새 버전 | 하루에 몇 번 GitHub에 이 저장소의 새 배포판이 있는지 묻습니다. *설정 → 정보*에서 끕니다. |
| 날씨, 달력, GitHub 활동, AI 한도 | Smooth와 같습니다. 직접 켜기 전에는 아무것도 보내지 않습니다. |

치지직의 이 주소들은 공식 문서가 없는 공개 API입니다. 치지직이 바꾸면 방송 표시가 멈출 수 있습니다.

## 라이선스

StellaDesk는 [GNU GPL 버전 3](LICENSE)으로 배포되는 자유 소프트웨어입니다. Smooth가 GPL-3.0이므로 이를 고친 StellaDesk도 같은 라이선스를 따릅니다.
`crates/motion`, `crates/shapes`, `crates/compose`는 원본 그대로 MIT 또는 Apache-2.0입니다. 원저작자와 변경 내용은 [NOTICE.md](NOTICE.md)에 있습니다.

이 라이선스는 코드에만 적용됩니다. 스텔라이브의 이름·로고·캐릭터는 포함되어 있지 않으며 이 라이선스로 허락되는 것도 아닙니다.
로고를 넣어서 배포하거나 스크린샷을 올릴 때는 스텔라이브가 공지한 2차 창작 관련 안내를 직접 확인하세요.

날씨 데이터는 [Open-Meteo](https://open-meteo.com), CC BY 4.0.
