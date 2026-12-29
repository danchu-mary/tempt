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
WizardStyle=modern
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
#if FileExists(CompilerPath + "Languages\Korean.isl")
ko.Registering=바로 가기를 만드는 중입니다...
ko.Launch=StellaDesk 시작하기
#endif
#if FileExists(CompilerPath + "Languages\Japanese.isl")
ja.Registering=ショートカットを作成しています...
ja.Launch=StellaDesk を起動
#endif

[Files]
Source: "..\target\release\stelladesk.exe"; DestDir: "{app}"; Flags: ignoreversion

[Run]
; 바로 가기, "설치된 앱" 항목, 자동 시작 경로를 프로그램이 직접 등록
Filename: "{app}\stelladesk.exe"; Parameters: "--install"; StatusMsg: "{cm:Registering}"; Flags: runhidden waituntilterminated
Filename: "{app}\stelladesk.exe"; Description: "{cm:Launch}"; Flags: nowait postinstall skipifsilent

[Code]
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
