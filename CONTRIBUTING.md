# StellaDesk 고치기

먼저 [docs/DESIGN.md](docs/DESIGN.md)를 읽어 주세요. 길지 않고, 지켜야 하는 규칙이 적혀 있습니다.
버그와 변경 제안은 이 GitHub 저장소에 올려 주세요. 바탕이 된 Smooth 자체에 관한 것은 [Smooth](https://github.com/fursonek/smooth)에 보내는 편이 좋습니다.

## 빌드

[Rust](https://rustup.rs)와 Visual Studio C++ 빌드 도구만 있으면 됩니다.

```
cargo build -p smooth-shell --profile fast     몇 초 만에 빌드되고 릴리스처럼 동작합니다
target\fast\stelladesk.exe --try               작업 표시줄 옆에서 실행되고 키를 가져가지 않습니다
```

작업하는 동안에는 `--try`를 써 주세요. 작업 표시줄을 숨긴 상태에서 문제가 생기면 `stelladesk --restore`로 되돌립니다.

## 변경을 보내기 전에

```
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
```

- 로직은 `core`에 두고 테스트를 붙입니다. 테스트할 수 있는 버그는 고치기 전에 실패하던 테스트를 함께 넣습니다.
- 뷰를 바꾸면 그림을 붙입니다. `stelladesk --render home out.png`로 어두운 테마와 밝은 테마를 만들고, 문구가 긴 `de`나 `ru`로도
  한 번 만듭니다. 이 명령은 잘린 문구도 알려 줍니다.
- 아무 일도 없을 때는 아무것도 실행되면 안 됩니다. 타이머나 애니메이션을 바꿨다면 가만히 둔 프로그램의 프로세서 시간을 확인합니다.
- 작업 표시줄 근처의 코드는 어느 순간에 `taskkill /F`를 당해도 문제가 없어야 합니다.
- `unsafe`는 `platform`, `compose`, 그리고 `shell`의 창 관련 파일 몇 개에만 두고, 필요한 호출 바로 옆에 씁니다.
- 화면에 나오는 문구는 `tr("…")`을 거칩니다. 영어가 키이고, 다른 언어는 `crates/core/src/lang/`의 파일에 한 줄씩 있습니다.
  값이 들어가는 문장은 `{}`를 넣은 문구 하나로 씁니다. 언어마다 어순이 다르므로 조각을 이어 붙이지 않습니다.
- 의존성을 추가하려면 이유가 있어야 합니다. 일부러 적게 유지하고 있습니다.
- 새로 쓰는 코드 주석은 한국어로 짧게, 무엇인지 알아볼 수 있을 만큼만 씁니다.

## 언어

번역을 고치는 일은 파일 하나의 한 줄을 바꾸는 것이며 언제나 환영합니다. 언어를 추가하려면 `lang/pl.txt`를 복사하고 `i18n.rs`의
`languages!`에 이름을 넣습니다. 설정의 목록, Windows 언어 감지, `--render`가 알아서 반영하고, 다른 파일에 있는 문구가 모두 있는지
테스트가 확인합니다. 파일 맨 위에는 다음을 적습니다.

- `@tags`: Windows가 그 언어를 부르는 이름입니다(예: `zh-TW|zh-HK`). 파일 이름과 다를 때만 필요합니다.
- `@plural`: 수에 따른 형태의 개수입니다. `one`, `one-other`, `french`, `czech`, `polish`, `east-slavic` 중 하나입니다.
  키가 `one|many` 꼴인 문구는 그만큼의 형태가 필요합니다. 수는 맨 앞에 붙거나 `{}`가 있는 자리에 들어갑니다.
- `@long_date`, `@month_year`, `@months`(날짜 안에서), `@months_nominative`(단독으로), `@days`, `@days_short`, `@units`.
- `@add_…`: 일정을 추가하거나 타이머를 시작할 때 알아듣는 단어이며 쉼표로 구분합니다. `@add_short`는 요일 이름이면서 일반 단어이기도 한 것,
  `@add_joiners`는 날짜나 시간 앞에 오는 단어("on", "at"), `@add_at`은 그중 시간 앞에만 오는 단어입니다.

결과는 `stelladesk --render settings-general out.png de`로 확인합니다. `quick`, `home`, `settings-bar`, `settings-ai`처럼 좁은 곳도 봅니다.
이 명령은 잘린 문구를 알려 줍니다.

## 배포

1. [CHANGELOG.md](CHANGELOG.md) 맨 위에 `## x.y.z` 절을 씁니다. 이 글이 배포 설명이 되고, 사용자가 업데이트 전에 읽습니다.
   제목, 목록, 일반 문장만 씁니다. 프로그램은 그 밖의 것을 보여 주지 않습니다.
2. `Cargo.toml`에 같은 버전을 적고 `cargo check`를 실행해 `Cargo.lock`을 맞춥니다.
3. 커밋한 뒤 `git tag vx.y.z`와 `git push origin main vx.y.z`를 실행합니다.

[워크플로](.github/workflows/release.yml)가 셋을 비교하고 테스트, 빌드, 게시를 합니다. 실행 중인 StellaDesk는 모두 여섯 시간 안에 새 버전을
안내하므로, 태그를 붙이기 전에 빌드를 직접 써 봅니다. 배포를 취소하려면 GitHub에서 지우고 더 높은 번호로 다시 냅니다. 낮은 번호로는 아무도 돌아가지 않습니다.

## 문제 신고

Windows 빌드 번호(`winver`), 화면 수와 배율, `--try`에서도 생기는지를 적어 주세요. StellaDesk가 스스로 꺼졌다면
`%LOCALAPPDATA%\StellaDesk\crash.txt`를 첨부해 주세요.

## 라이선스

`motion`, `shapes`, `compose`에 대한 기여는 사용하는 쪽이 MIT와 Apache-2.0 중에서 고를 수 있습니다. 나머지는 모두 GPL-3.0입니다.
