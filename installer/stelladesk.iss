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
; 화면은 아래 Code 구역에서 직접 그림. 기본 마법사 화면은 그 아래에 가려 두고, 오류가 났을 때만 보임
DisableWelcomePage=no
; 시작할 때 언어를 고름
ShowLanguageDialog=yes
; 실행 중인 StellaDesk는 묻지 않고 닫음. 물어보는 화면이 뜨면 설치가 거기서 멈춘 것처럼 보임
CloseApplications=force
RestartApplications=no
WizardResizable=no
WizardSmallImageFile=art\small.bmp
; 어두운 스타일은 쓰지 않음: 스타일이 글자 색을 덮어써서 단추 글자가 안 보이게 됨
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
en.About=A taskbar for Windows 11 in the colours of your Stella
en.Install=Install
en.Quiet=Installs for you alone. No administrator rights needed.
en.Working=Installing...
en.Done=StellaDesk is ready
en.Later=Close
en.Fan=A fan project, not connected with StelLive or its members.
#if FileExists(CompilerPath + "Languages\Korean.isl")
ko.Registering=바로 가기를 만드는 중입니다...
ko.Launch=StellaDesk 시작하기
ko.About=좋아하는 스텔라의 색으로 꾸미는 Windows 11 작업 표시줄
ko.Install=설치
ko.Quiet=현재 사용자에게만 설치하며 관리자 권한이 필요하지 않습니다.
ko.Working=설치하는 중입니다...
ko.Done=StellaDesk를 쓸 준비가 되었습니다
ko.Later=닫기
ko.Fan=팬이 만든 비공식 프로그램이며, 스텔라이브 및 소속 스텔라와 무관합니다.
#endif
#if FileExists(CompilerPath + "Languages\Japanese.isl")
ja.Registering=ショートカットを作成しています...
ja.Launch=StellaDesk を起動
ja.About=好きなステラの色で彩る Windows 11 のタスクバー
ja.Install=インストール
ja.Quiet=現在のユーザーにだけインストールします。管理者権限は必要ありません。
ja.Working=インストールしています...
ja.Done=StellaDesk の準備ができました
ja.Later=閉じる
ja.Fan=ファンが作った非公式のプログラムで、ステライブおよび所属ステラとは関係ありません。
#endif

[Files]
Source: "..\target\release\stelladesk.exe"; DestDir: "{app}"; Flags: ignoreversion
; 설치 화면의 그림. 설치 폴더에는 넣지 않음
Source: "art\*.bmp"; Flags: dontcopy

[Run]
; 바로 가기, "설치된 앱" 항목, 자동 시작 경로를 프로그램이 직접 등록
Filename: "{app}\stelladesk.exe"; Parameters: "--install"; StatusMsg: "{cm:Registering}"; Flags: runhidden waituntilterminated
Filename: "{app}\stelladesk.exe"; Description: "{cm:Launch}"; Flags: nowait postinstall skipifsilent

[Code]
// 설치 화면: 기본 마법사 화면을 한 장의 판으로 덮고, 그 위에 그림과 글자를 직접 놓음.
// 판은 환영, 설치 중, 완료 세 화면에서만 보이고, 그 밖의 화면(오류 안내 등)에서는 기본 화면이 나옴.
// 그림의 크기는 installer\art.py 의 숫자와 같아야 함
const
  TEXT_COLOUR = $F8F6F6;
  DIM_COLOUR = $BAB4B9;
  FAINT_COLOUR = $807A7E;
  INK_COLOUR = $1F1D21;

  WM_SYSCOMMAND = $0112;
  SC_DRAG = $F012;
  // DWMWA_WINDOW_CORNER_PREFERENCE 와 DWMWCP_ROUND
  CORNERS = 33;
  ROUNDED = 2;

var
  Stage: TPanel;
  Go, Track, Fill: TBitmapImage;
  GoText, Line, Note, Later: TLabel;

function ReleaseCapture: BOOL; external 'ReleaseCapture@user32.dll stdcall';
function DwmSetWindowAttribute(Wnd: HWND; Attr: Integer; var Value: Integer; Size: Integer): Integer; external 'DwmSetWindowAttribute@dwmapi.dll stdcall';

// 제목 표시줄이 없으므로 화면의 빈 곳을 잡고 창을 옮김
procedure Grab(Sender: TObject; Button: TMouseButton; Shift: TShiftState; X, Y: Integer);
begin
  ReleaseCapture;
  SendMessage(WizardForm.Handle, WM_SYSCOMMAND, SC_DRAG, 0);
end;

procedure Shut(Sender: TObject);
begin
  WizardForm.Close;
end;

function Art(Name: String): String;
begin
  ExtractTemporaryFile(Name);
  Result := ExpandConstant('{tmp}\') + Name;
end;

function Picture(Name: String; X, Y, W, H: Integer): TBitmapImage;
begin
  Result := TBitmapImage.Create(Stage);
  Result.Parent := Stage;
  Result.Stretch := True;
  Result.SetBounds(X, Y, W, H);
  Result.Bitmap.LoadFromFile(Art(Name));
end;

// 가운데에 맞춘 한 줄
function Words(S: String; Y, Size: Integer; Colour: TColor; Bold: Boolean): TLabel;
begin
  Result := TLabel.Create(Stage);
  Result.Parent := Stage;
  Result.AutoSize := False;
  Result.Transparent := True;
  Result.Alignment := taCenter;
  Result.Font.Size := Size;
  Result.Font.Color := Colour;
  if Bold then
    Result.Font.Style := [fsBold];
  Result.Caption := S;
  Result.SetBounds(ScaleX(24), Y, Stage.Width - ScaleX(48), ScaleY(Size * 2 + 4));
end;

procedure Onward(Sender: TObject);
begin
  WizardForm.NextButton.OnClick(WizardForm.NextButton);
end;

// 끝 화면의 [닫기]: 시작하지 않고 마침
procedure Leave(Sender: TObject);
begin
  if WizardForm.RunList.Items.Count > 0 then
    WizardForm.RunList.Checked[0] := False;
  WizardForm.NextButton.OnClick(WizardForm.NextButton);
end;

procedure InitializeWizard;
var
  W, H, S, BW, BH, Corner: Integer;
  Mark: String;
  Grip, X: TLabel;
begin
  // Windows의 제목 표시줄과 창 틀을 없애고, 모서리만 둥글게 남김
  WizardForm.BorderStyle := bsNone;
  Corner := ROUNDED;
  DwmSetWindowAttribute(WizardForm.Handle, CORNERS, Corner, 4);
  W := WizardForm.ClientWidth;
  H := WizardForm.ClientHeight;
  Stage := TPanel.Create(WizardForm);
  Stage.Parent := WizardForm;
  Stage.BevelOuter := bvNone;
  Stage.Caption := '';
  Stage.SetBounds(0, 0, W, H);

  Picture('back.bmp', 0, 0, W, H);
  // 오른쪽 아래에 걸치는 큰 별
  S := ScaleX(280);
  Picture('star.bmp', W - S * 64 div 100, H - S * 60 div 100, S, S);
  // 로고와 이름. 한국어로 설치하면 이름이 한글
  if ActiveLanguage = 'ko' then
    Mark := 'mark-ko.bmp'
  else
    Mark := 'mark.bmp';
  Picture(Mark, (W - ScaleX(300)) div 2, ScaleY(40), ScaleX(300), ScaleY(170));
  Words(CustomMessage('About'), ScaleY(218), 10, DIM_COLOUR, False);

  // 창을 옮기는 손잡이: 화면 전체. 이 뒤에 만드는 단추와 글자는 그 위에 놓임
  Grip := TLabel.Create(Stage);
  Grip.Parent := Stage;
  Grip.AutoSize := False;
  Grip.Transparent := True;
  Grip.Caption := '';
  Grip.SetBounds(0, 0, W, H);
  Grip.OnMouseDown := @Grab;
  // 닫기
  X := Words('×', ScaleY(6), 15, DIM_COLOUR, False);
  X.SetBounds(W - ScaleX(44), ScaleY(6), ScaleX(36), ScaleY(32));
  X.Cursor := crHand;
  X.OnClick := @Shut;

  // 단추: 그림 위에 글자. 둘 다 눌림
  BW := ScaleX(220);
  BH := ScaleY(46);
  Go := Picture('button.bmp', (W - BW) div 2, H - ScaleY(126), BW, BH);
  Go.Cursor := crHand;
  Go.OnClick := @Onward;
  GoText := Words(CustomMessage('Install'), Go.Top + ScaleY(11), 11, INK_COLOUR, True);
  GoText.SetBounds(Go.Left, Go.Top + ScaleY(11), BW, BH - ScaleY(11));
  GoText.Cursor := crHand;
  GoText.OnClick := @Onward;

  // 설치 중: 가는 진행 막대
  Track := Picture('track.bmp', (W - ScaleX(300)) div 2, H - ScaleY(104), ScaleX(300), ScaleY(4));
  Fill := Picture('fill.bmp', Track.Left, Track.Top, 0, Track.Height);
  Line := Words('', H - ScaleY(150), 11, TEXT_COLOUR, True);
  Note := Words(CustomMessage('Quiet'), H - ScaleY(70), 8, FAINT_COLOUR, False);
  Later := Words(CustomMessage('Later'), H - ScaleY(70), 9, DIM_COLOUR, False);
  Later.Cursor := crHand;
  Later.OnClick := @Leave;
  Words(CustomMessage('Fan'), H - ScaleY(28), 7, FAINT_COLOUR, False);

  Track.Visible := False;
  Fill.Visible := False;
  Later.Visible := False;
  Stage.BringToFront;
end;

procedure CurPageChanged(CurPageID: Integer);
var
  Working, Done: Boolean;
begin
  // 준비 화면은 가리지 않음: 그 화면이 뜨면 사용자가 골라야 할 것이 있다는 뜻
  Working := CurPageID = wpInstalling;
  Done := CurPageID = wpFinished;
  // 그 밖의 화면은 기본 모양으로 보여 줌: 무엇이 잘못됐는지 읽을 수 있어야 함
  Stage.Visible := (CurPageID = wpWelcome) or Working or Done;
  Go.Visible := not Working;
  GoText.Visible := not Working;
  Track.Visible := Working;
  Fill.Visible := Working;
  Note.Visible := CurPageID = wpWelcome;
  Later.Visible := Done;
  if Working then
    Line.Caption := CustomMessage('Working')
  else if Done then
  begin
    Line.Caption := CustomMessage('Done');
    GoText.Caption := CustomMessage('Launch');
  end
  else
    Line.Caption := '';
  if Stage.Visible then
    Stage.BringToFront;
end;

procedure CurInstallProgressChanged(CurProgress, MaxProgress: Integer);
begin
  if MaxProgress > 0 then
    Fill.Width := Track.Width * CurProgress div MaxProgress;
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
