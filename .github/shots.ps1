# 실제 Windows에서 StellaDesk를 띄우고 화면을 찍습니다.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing, System.Windows.Forms, UIAutomationClient, UIAutomationTypes
Add-Type -Namespace Native -Name Mouse -MemberDefinition @'
[DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
[DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint dx, uint dy, uint data, System.UIntPtr extra);
'@

$shots = (New-Item -ItemType Directory -Force shots).FullName
$exe = (Resolve-Path target\release\stelladesk.exe).Path

# 설정: 환영 화면 생략, 최애 지정
$dir = Join-Path $env:RUNNER_TEMP 'stelladesk'
New-Item -ItemType Directory -Force $dir | Out-Null
Set-Content -Encoding utf8 (Join-Path $dir 'config.toml') "[general]`nwelcomed = true`n`n[stella]`noshi = `"tabi`"`n"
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

# 접근성 트리에서 로고 섬 찾기
$auto = [System.Windows.Automation.AutomationElement]
$mine = New-Object System.Windows.Automation.PropertyCondition($auto::ProcessIdProperty, $p.Id)
$all = $auto::RootElement.FindAll('Descendants', $mine)
$all | ForEach-Object { '{0} | {1} | {2}' -f $_.Current.ControlType.ProgrammaticName, $_.Current.Name, $_.Current.BoundingRectangle } | Set-Content -Encoding utf8 (Join-Path $shots 'tree.txt')
$logo = $all | Where-Object { $_.Current.Name -eq 'StelLive' } | Select-Object -First 1
if ($logo) {
    # 로고 섬 누르기
    $r = $logo.Current.BoundingRectangle
    [Native.Mouse]::SetCursorPos([int]($r.X + $r.Width / 2), [int]($r.Y + $r.Height / 2)) | Out-Null
    Start-Sleep -Milliseconds 800
    Shot 'hover'
    [Native.Mouse]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero)
    [Native.Mouse]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep 4
    Shot 'members'
} else {
    '로고 섬을 찾지 못했습니다.'
}

& $exe --quit
Start-Sleep 2
Copy-Item (Join-Path $dir '*.txt'), (Join-Path $dir '*.toml') $shots -ErrorAction SilentlyContinue
if (-not $logo) { exit 1 }
