param(
    [string]$Binary = (Join-Path $PSScriptRoot '../target/fast/smooth.exe'),
    [string]$OutputDirectory = (Join-Path $PSScriptRoot '../out/hanoi')
)
$ErrorActionPreference = 'Stop'
$Binary = (Resolve-Path -LiteralPath $Binary).Path
New-Item -ItemType Directory -Force -Path $OutputDirectory | Out-Null
$OutputDirectory = (Resolve-Path -LiteralPath $OutputDirectory).Path
$cases = @(
    @{ Name = 'hanoi-1366-150'; View = 'bar'; Extra = @('screen=1366x768', 'scale=1.5') },
    @{ Name = 'hanoi-1920-100'; View = 'bar'; Extra = @('screen=1920x1080', 'scale=1') },
    @{ Name = 'hanoi-1280-200'; View = 'bar'; Extra = @('screen=1280x720', 'scale=2') },
    @{ Name = 'hanoi-light'; View = 'bar'; Extra = @('screen=1366x768', 'light') },
    @{ Name = 'hanoi-contrast'; View = 'bar'; Extra = @('screen=1366x768', 'contrast') },
    @{ Name = 'hanoi-top'; View = 'bar'; Extra = @('screen=1366x768', "set=bar.edge='top'") },
    @{ Name = 'hanoi-left'; View = 'bar'; Extra = @('screen=1366x768', "set=bar.edge='left'") },
    @{ Name = 'hanoi-settings'; View = 'settings-look'; Extra = @('scroll=2900', 'vi', 'scale=1.5') },
    @{ Name = 'aquarium-regression'; View = 'bar'; Extra = @('screen=1366x768', "set=look.preset='aquarium'") },
    @{ Name = 'hanoi-repeat'; View = 'bar'; Extra = @('screen=1366x768', 'scale=1.5') }
)
foreach ($case in $cases) {
    $png = Join-Path $OutputDirectory ($case.Name + '.png')
    $stderr = Join-Path $OutputDirectory ($case.Name + '.stderr.txt')
    $stdout = Join-Path $OutputDirectory ($case.Name + '.stdout.txt')
    $argsForRender = @('--render', $case.View, ('"' + $png + '"'), "set=look.preset='hanoi'") + $case.Extra
    $started = Get-Date
    $process = Start-Process -FilePath $Binary -ArgumentList $argsForRender -WindowStyle Hidden -PassThru -RedirectStandardError $stderr -RedirectStandardOutput $stdout
    # Windows PowerShell 5.1 leaves ExitCode empty for a redirected -PassThru process unless its handle is read first.
    $null = $process.Handle
    if (-not $process.WaitForExit(60000)) {
        # Only the render process started by this script, never the user's live dock.
        $process.Kill()
        throw "Render timed out: $($case.Name)"
    }
    $process.WaitForExit()
    if ($process.ExitCode -ne 0) { throw "Render failed: $($case.Name), exit $($process.ExitCode); see $stderr" }
    $file = Get-Item -LiteralPath $png
    if ($file.Length -lt 1000 -or $file.LastWriteTime -lt $started.AddSeconds(-2)) { throw "Missing or stale render: $png" }
    $errors = Get-Content -LiteralPath $stderr -Raw
    if ($errors -match 'no such setting|could not be decoded|unknown view') { throw "Invalid render: $errors" }
    Write-Output "$($case.Name): PASS ($($file.Length) bytes)"
}
