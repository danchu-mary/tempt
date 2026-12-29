# 실제 Windows에서 StellaDesk를 띄우고 화면을 찍습니다.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing, System.Windows.Forms, UIAutomationClient, UIAutomationTypes
Add-Type -Namespace Native -Name Mouse -MemberDefinition @'
[DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
[DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint dx, uint dy, uint data, System.UIntPtr extra);
'@

$shots = (New-Item -ItemType Directory -Force shots).FullName
$exe = (Resolve-Path target\release\stelladesk.exe).Path

# 설정: 환영 화면 생략, 한국어, 먼저 보일 멤버와 시작 버튼 로고 지정
$dir = Join-Path $env:RUNNER_TEMP 'stelladesk'
New-Item -ItemType Directory -Force $dir | Out-Null
Set-Content -Encoding utf8 (Join-Path $dir 'config.toml') "[general]`nwelcomed = true`nlanguage = `"ko`"`n`n[stella]`nfirst = `"tabi`"`nlogo = `"tabi`"`n"
$env:STELLADESK_HOME = $dir

try { Set-DisplayResolution -Width 1920 -Height 1080 -Force } catch { "해상도 변경 실패: $_" }

function Shot($name) {
    $b = [System.Windows.Forms.SystemInformation]::VirtualScreen
    $bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
    $bmp.Save((Join-Path $shots "$name.png"))
    $g.Dispose(); $bmp.Dispose()
}

$p = Start-Process $exe -ArgumentList '--try' -PassThru
# 방송 상태와 로고를 받을 시간
Start-Sleep 25
Shot 'bar'

$auto = [System.Windows.Automation.AutomationElement]
$mine = New-Object System.Windows.Automation.PropertyCondition($auto::ProcessIdProperty, $p.Id)
function Tree($name) {
    $all = $auto::RootElement.FindAll('Descendants', $mine)
    $all | ForEach-Object { '{0} | {1} | {2}' -f $_.Current.ControlType.ProgrammaticName, $_.Current.Name, $_.Current.BoundingRectangle } | Set-Content -Encoding utf8 (Join-Path $shots "$name.txt")
    return $all
}
function Click($e) {
    $r = $e.Current.BoundingRectangle
    [Native.Mouse]::SetCursorPos([int]($r.X + $r.Width / 2), [int]($r.Y + $r.Height / 2)) | Out-Null
    Start-Sleep -Milliseconds 600
    [Native.Mouse]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero)
    [Native.Mouse]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
}
function Button($all, $test) {
    $all | Where-Object { $_.Current.ControlType.ProgrammaticName -eq 'ControlType.Button' -and (& $test $_.Current.Name) } | Select-Object -First 1
}

# 방송 알약을 눌러 멤버 목록 펼치기. 쉬는 동안의 이름은 스텔라이브, 방송 중이면 "멤버: 제목"
$all = Tree 'tree'
$pill = Button $all { param($n) $n -eq '스텔라이브' }
if (-not $pill) { $pill = Button $all { param($n) $n -match '^(아야츠노|사키하네|시라유키|네네코|아카네|아라하시|텐코|아오쿠모|하나코|유즈하|시즈키|코가네|하나요|토키노) .+: ' } }
if ($pill) {
    Click $pill
    Start-Sleep 4
    Shot 'lives'
    Tree 'tree-lives' | Out-Null
    [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
    Start-Sleep 2
} else {
    '방송 알약을 찾지 못했습니다.'
}

# 시작 버튼을 눌러 앱 섬에서 시작 메뉴 펼치기
$start = Button (Tree 'tree') { param($n) $n -eq '시작' }
if ($start) {
    Click $start
    Start-Sleep 4
    Shot 'start'
    [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
    Start-Sleep 2
} else {
    '시작 버튼을 찾지 못했습니다.'
}

# 실행 중에 한 번 더 실행하면 설정 창이 열림
& $exe
Start-Sleep 5
Shot 'settings'
Tree 'tree-settings' | Out-Null

& $exe --quit
Start-Sleep 2
Copy-Item (Join-Path $dir '*.txt'), (Join-Path $dir '*.toml') $shots -ErrorAction SilentlyContinue

# 시연 데이터로 그린 화면: 설정의 모든 탭을 끝까지, 그리고 멤버 목록과 막대
$pages = 'stella', 'general', 'look', 'bar', 'home', 'search', 'alerts', 'keys', 'feeds', 'privacy', 'about'
$n = 0
foreach ($page in $pages) {
    $n++
    $seen = @()
    foreach ($down in 0, 440, 880, 1320, 1760, 2200) {
        $file = Join-Path $shots ('tab-{0:d2}-{1}-{2}.png' -f $n, $page, ($down / 440 + 1))
        & $exe --render "settings-$page" $file ko scale=1.5 "scroll=$down" | Out-Null
        if (-not (Test-Path $file)) { break }
        # 더 내려갈 곳이 없으면 같은 그림이 나옴
        $hash = (Get-FileHash $file).Hash
        if ($seen -contains $hash) { Remove-Item $file; break }
        $seen += $hash
    }
}
foreach ($lang in 'ko', 'ja', 'en') {
    foreach ($view in 'settings-stella', 'lives', 'bar') {
        & $exe --render $view (Join-Path $shots "render-$view-$lang.png") $lang scale=1.5 | Out-Null
    }
}

if (-not $pill -or -not $start) { exit 1 }
