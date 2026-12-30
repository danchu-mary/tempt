; StellaDesk 설치 프로그램 (Inno Setup 6)
; 빌드: iscc /DVersion=0.1.0 installer\stelladesk.iss  → target\release\StellaDesk-Setup.exe
; 파일만 복사하고, 바로 가기와 "설치된 앱" 등록은 stelladesk.exe --install 이 맡습니다.
; 그래서 직접 --install 한 것과 결과가 같고, 제거와 자동 업데이트도 그대로 동작합니다.

#ifndef Version
  #define Version "0.0.0"
#endif

[Setup]
AppId=StellaDesk
AppName=StellaDesk
AppVersion={#Version}
AppVerName=StellaDesk {#Version}
AppPublisher=Stellarium
AppPublisherURL=https://github.com/tabiluv/stella_desk
AppSupportURL=https://github.com/tabiluv/stella_desk/issues
VersionInfoVersion={#Version}
; 관리자 권한 없이 현재 사용자에게만 설치
PrivilegesRequired=lowest
; 프로그램이 자신을 찾는 위치와 같아야 하므로 폴더를 고르지 않음
DefaultDirName={localappdata}\Programs\StellaDesk
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
; 제거 항목은 stelladesk.exe --install 이 등록
Uninstallable=no
CreateUninstallRegKey=no
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.22000
SetupIconFile=..\crates\shell\res\stelladesk.ico
; 첫 화면과 끝 화면에 로고 그림을 보여 줌
DisableWelcomePage=no
; 그림은 installer\art.py 가 로고에서 만듦. 배율마다 한 장씩
WizardImageFile=art\side-100.bmp,art\side-150.bmp,art\side-200.bmp
#if Ver >= 0x06060000
; Windows의 밝게·어둡게를 따르고, 작은 로고는 바탕이 비침
WizardStyle=modern dynamic
WizardSmallImageFile=art\small-100.png,art\small-150.png,art\small-200.png
WizardSmallImageFileDynamicDark=art\small-100.png,art\small-150.png,art\small-200.png
WizardImageFileDynamicDark=art\side-100.bmp,art\side-150.bmp,art\side-200.bmp
#else
WizardStyle=modern
WizardSmallImageFile=art\small-100.bmp,art\small-150.bmp,art\small-200.bmp
#endif
Compression=lzma2
SolidCompression=yes
OutputDir=..\target\release
OutputBaseFilename=StellaDesk-Setup

[Languages]
#if FileExists(CompilerPath + "Languages\Korean.isl")
Name: "ko"; MessagesFile: "compiler:Languages\Korean.isl"
#endif
Name: "en"; MessagesFile: "compiler:Default.isl"
#if FileExists(CompilerPath + "Languages\Japanese.isl")
Name: "ja"; MessagesFile: "compiler:Languages\Japanese.isl"
#endif

[CustomMessages]
en.Registering=Adding the shortcut...
en.Launch=Start StellaDesk
en.Hello=Welcome to StellaDesk
en.About=A taskbar for Windows 11 in the colours of your Stella.%n%nIt installs for you alone, and needs no administrator rights. If StellaDesk is running it closes for a moment and comes back.%n%nPress Install to begin.
en.Done=StellaDesk is ready
#if FileExists(CompilerPath + "Languages\Korean.isl")
ko.Registering=바로 가기를 만드는 중입니다...
ko.Launch=StellaDesk 시작하기
ko.Hello=StellaDesk에 오신 것을 환영합니다
ko.About=좋아하는 스텔라의 색으로 꾸미는 Windows 11 작업 표시줄입니다.%n%n현재 사용자에게만 설치하며 관리자 권한이 필요하지 않습니다. StellaDesk가 실행 중이면 잠시 닫았다가 다시 엽니다.%n%n[설치]를 누르면 시작합니다.
ko.Done=StellaDesk를 쓸 준비가 되었습니다
#endif
#if FileExists(CompilerPath + "Languages\Japanese.isl")
ja.Registering=ショートカットを作成しています...
ja.Launch=StellaDesk を起動
ja.Hello=StellaDesk へようこそ
ja.About=好きなステラの色で彩る Windows 11 のタスクバーです。%n%n現在のユーザーにだけインストールし、管理者権限は必要ありません。StellaDesk が実行中の場合は、いったん閉じてから開き直します。%n%n[インストール] を押すと始まります。
ja.Done=StellaDesk の準備ができました
#endif

[Files]
Source: "..\target\release\stelladesk.exe"; DestDir: "{app}"; Flags: ignoreversion
#if FileExists(CompilerPath + "Languages\Korean.isl")
; 한국어로 설치할 때 쓰는 옆 그림. 설치 폴더에는 넣지 않음
Source: "art\side-ko-*.bmp"; Flags: dontcopy
#endif

[Run]
; 바로 가기, "설치된 앱" 항목, 자동 시작 경로를 프로그램이 직접 등록
Filename: "{app}\stelladesk.exe"; Parameters: "--install"; StatusMsg: "{cm:Registering}"; Flags: runhidden waituntilterminated
Filename: "{app}\stelladesk.exe"; Description: "{cm:Launch}"; Flags: nowait postinstall skipifsilent

[Code]
// 제목을 스텔라 색으로 크게
procedure Title(L: TNewStaticText; S: String);
begin
  L.Caption := S;
  L.Font.Color := $E2786D;
  L.Font.Style := [fsBold];
end;

// 한국어로 설치하면 이름이 한글로 적힌 그림으로 바꿈
procedure Korean;
var
  Name: String;
begin
  if ActiveLanguage <> 'ko' then
    Exit;
  if ScaleY(100) <= 100 then
    Name := 'side-ko-100.bmp'
  else if ScaleY(100) <= 150 then
    Name := 'side-ko-150.bmp'
  else
    Name := 'side-ko-200.bmp';
  try
    ExtractTemporaryFile(Name);
    WizardForm.WizardBitmapImage.Bitmap.LoadFromFile(ExpandConstant('{tmp}\') + Name);
    WizardForm.WizardBitmapImage2.Bitmap.LoadFromFile(ExpandConstant('{tmp}\') + Name);
  except
    // 못 바꾸면 영어 그림 그대로
  end;
end;

procedure InitializeWizard;
begin
  Korean;
  Title(WizardForm.WelcomeLabel1, CustomMessage('Hello'));
  WizardForm.WelcomeLabel2.Caption := CustomMessage('About');
  Title(WizardForm.FinishedHeadingLabel, CustomMessage('Done'));
  WizardForm.PageNameLabel.Font.Color := $E2786D;
end;

// 이미 실행 중이면 끝내고 Windows 작업 표시줄을 되돌린 뒤 파일을 바꿈
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Old: String;
  Code: Integer;
begin
  Result := '';
  Old := ExpandConstant('{app}\stelladesk.exe');
  if FileExists(Old) then
    Exec(Old, '--quit', '', SW_HIDE, ewWaitUntilTerminated, Code);
end;
