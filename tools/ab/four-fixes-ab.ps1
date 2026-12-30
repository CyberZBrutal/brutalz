<#
.SYNOPSIS
  Runs the A/B test of docs/TEST-four-fixes.md and works out its table.

.DESCRIPTION
  One larp.exe, two sets of LARP_ switches ("arms"), a new process for every run, in the order
  A B, B A, A B, ... Each run is the same VIrage flight, started through bin\launch.ps1 as play is, with
  PresentMon recording beside it. Nothing of the package is changed but mods\ (VIrage's files) and logs\.

  -Mode ab       the fps, 1% low, frame time and latency comparison
  -Mode starts   short flights of one arm, over and over: counts the starts that fix 2 saved or that stopped
  -Mode report   only works out the table again from an -Out folder

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File four-fixes-ab.ps1 -Mode ab -Package D:\brutalz-test `
    -Virage D:\virage-headless -PresentMon D:\PresentMon.exe -Out D:\ab-all -B all -Pairs 5
#>
[CmdletBinding()]
param(
    [ValidateSet('ab', 'starts', 'report')][string]$Mode = 'ab',
    [string]$Package,
    [string]$Virage,
    [string]$PresentMon,
    [Parameter(Mandatory)][string]$Out,
    [ValidateSet('old', 'all', 'bind', 'pool', 'rr', 'cap')][string]$A = 'old',
    [ValidateSet('old', 'all', 'bind', 'pool', 'rr', 'cap')][string]$B = 'all',
    [int]$Pairs = 5,
    [int]$Starts = 64,
    [string]$Track = 'tracks\zones\fast-drive.toml',
    [ValidateSet('dlss', 'dlss-rr', 'fsr', 'off')][string]$Upscaler = 'dlss',
    [string]$Scale = 'native',
    [string]$Resolution = '3840x2160',
    [ValidateSet('off', '2x', '3x', '4x')][string]$FrameGeneration = 'off',
    [int]$TimeoutMinutes = 25,
    [string]$Shell = 'powershell'
)
$ErrorActionPreference = 'Stop'
$inv = [Globalization.CultureInfo]::InvariantCulture

# Every switch is written in both arms, so that no default decides.
$oldSwitches = [ordered]@{
    LARP_PSO_FIRST_BIND_LOCK = 'pso'
    LARP_POOL_WAIT           = '0'
    LARP_RR_JITTER_32        = '0'
    LARP_RR_AUTO_EXPOSURE    = '1'
    LARP_PTFX_DISPATCH_CAP   = '0'
}
$newSwitches = @{
    bind = @{ LARP_PSO_FIRST_BIND_LOCK = '1' }
    pool = @{ LARP_POOL_WAIT = '1' }
    rr   = @{ LARP_RR_JITTER_32 = '1'; LARP_RR_AUTO_EXPOSURE = '0' }
    cap  = @{ LARP_PTFX_DISPATCH_CAP = '1' }
}

function Get-ArmSwitches([string]$Arm) {
    $switches = [ordered]@{}
    foreach ($k in $oldSwitches.Keys) { $switches[$k] = $oldSwitches[$k] }
    $fixes = if ($Arm -eq 'all') { 'bind', 'pool', 'rr', 'cap' } elseif ($Arm -eq 'old') { @() } else { @($Arm) }
    foreach ($fix in $fixes) { foreach ($k in $newSwitches[$fix].Keys) { $switches[$k] = $newSwitches[$fix][$k] } }
    # The same picture settings in both arms.
    $switches['LARP_UPSCALER'] = $Upscaler
    if ($Upscaler -eq 'dlss-rr') { $switches['LARP_DLSS_RR_SCALE'] = $Scale; $switches['LARP_RR_HIT_DISTANCE'] = '1' }
    elseif ($Upscaler -ne 'off') { $switches['LARP_UPSCALER_SCALE'] = $Scale }
    $switches['LARP_RESOLUTION'] = $Resolution
    $switches['LARP_FRAME_GENERATION'] = $FrameGeneration
    $switches['LARP_REFLEX'] = 'on'
    $switches
}

function Assert-Setup {
    foreach ($p in 'Package', 'Virage') { if (-not (Get-Variable $p -ValueOnly)) { throw "-$p is needed" } }
    foreach ($f in 'bin\launch.ps1', 'bin\larp.exe') { if (-not (Test-Path (Join-Path $Package $f))) { throw "no $f in $Package" } }
    if (-not (Test-Path (Join-Path $Virage 'mods\VIrage.asi'))) { throw "no mods\VIrage.asi in $Virage (the headless zip)" }
    $envIni = Join-Path $Package 'env.ini'
    if (Test-Path $envIni) {
        $taken = @(Get-ArmSwitches 'all').Keys + 'LARP_NO_MODS' | Where-Object { Select-String -LiteralPath $envIni -Pattern "^\s*$_\s*=" -Quiet }
        if ($taken) { throw "env.ini sets $($taken -join ', ') and would win over this script: take those lines out" }
    }
    $mods = Join-Path $Package 'mods'
    $places = @($mods, (Join-Path $Package 'bin\mods'))
    if ($env:LOCALAPPDATA) { $places += Join-Path $env:LOCALAPPDATA 'larp\mods' }
    foreach ($place in $places) {
        $others = @(Get-ChildItem $place -File -ErrorAction SilentlyContinue | Where-Object { $_.Extension -in '.dll', '.asi' -and $_.Name -ne 'VIrage.asi' })
        if ($others) { throw "other mods in ${place}: $($others.Name -join ', '). Move them away: only VIrage may load" }
    }
    New-Item -ItemType Directory -Force $mods, $Out | Out-Null
    Copy-Item (Join-Path $Virage 'mods\*') $mods -Recurse -Force
}

function Write-Machine {
    $machine = [ordered]@{
        date        = (Get-Date).ToUniversalTime().ToString('s') + 'Z'
        larp_sha256 = (Get-FileHash (Join-Path $Package 'bin\larp.exe') -Algorithm SHA256).Hash
        mode = $Mode; a = $A; b = $B; track = $Track; upscaler = $Upscaler; scale = $Scale
        resolution = $Resolution; frame_generation = $FrameGeneration
    }
    try {
        $machine.cpu = (Get-CimInstance Win32_Processor | Select-Object -First 1).Name.Trim()
        $machine.gpu = @(Get-CimInstance Win32_VideoController | ForEach-Object { "$($_.Name) driver $($_.DriverVersion)" })
        $machine.ram_gb = [math]::Round((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory / 1GB, 1)
        $machine.windows = (Get-CimInstance Win32_OperatingSystem).Version
    } catch { $machine.note = 'hardware not read' }
    $machine | ConvertTo-Json | Set-Content (Join-Path $Out 'machine.json') -Encoding UTF8
}

# One start of the game, from launch to exit. Returns the game's exit code, or 'timeout'.
function Invoke-Run([string]$Arm, [string]$Name, [string]$Route, [int]$Runs, [int]$Warmup, [bool]$Record) {
    $run = Join-Path $Out $Name
    if (Test-Path $run) { throw "$run is there already: use a new -Out" }
    New-Item -ItemType Directory $run | Out-Null
    $switches = Get-ArmSwitches $Arm
    $switches.GetEnumerator() | ForEach-Object { "$($_.Key)=$($_.Value)" } | Set-Content (Join-Path $run 'switches.env') -Encoding ascii
    $vars = @{
        VIRAGE_AUTO = '1'; VIRAGE_EXIT = '1'; VIRAGE_ROUTE = $Route; VIRAGE_SERIES_DIR = $run
        VIRAGE_RUNS = "$Runs"; VIRAGE_WARMUP_RUNS = "$Warmup"; BENCHMARK_RUN_DIR = $run
    }
    foreach ($k in $vars.Keys) { [Environment]::SetEnvironmentVariable($k, $vars[$k], 'Process') }
    $log = "ab-$Name"
    $watch = $null
    try {
        if ($Record) {
            $watch = Start-Process $PresentMon -PassThru -NoNewWindow -RedirectStandardOutput (Join-Path $run 'presentmon.txt') -ArgumentList @(
                '--process_name', 'larp.exe', '--output_file', "`"$(Join-Path $run 'presentmon.csv')`"", '--qpc_time',
                '--track_pc_latency', '--session_name', 'four-fixes', '--stop_existing_session', '--no_console_stats')
        }
        $game = Start-Process $Shell -PassThru -NoNewWindow -RedirectStandardOutput (Join-Path $run 'launch.txt') -ArgumentList @(
            '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$(Join-Path $Package 'bin\launch.ps1')`"",
            '-LogName', $log, '-ToolEnv', "`"$(Join-Path $run 'switches.env')`"")
        $null = $game.Handle
        if ($game.WaitForExit($TimeoutMinutes * 60000)) { $code = $game.ExitCode } else {
            $code = 'timeout'
            $exe = Join-Path (Resolve-Path $Package).Path 'bin\larp.exe'
            Get-Process larp -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe } | Stop-Process -Force
            $null = $game.WaitForExit(30000)
        }
    } finally {
        if ($watch) {
            & $PresentMon --session_name four-fixes --terminate_existing_session | Out-Null
            if (-not $watch.WaitForExit(15000)) { Stop-Process -Id $watch.Id -Force }
        }
        foreach ($k in $vars.Keys) { [Environment]::SetEnvironmentVariable($k, $null, 'Process') }
    }
    $from = Join-Path $Package "logs\$log.log"
    if (Test-Path $from) { Copy-Item $from (Join-Path $run 'play.log') }
    [ordered]@{ arm = $Arm; exit = $code } | ConvertTo-Json | Set-Content (Join-Path $run 'run.json') -Encoding UTF8
    Write-Host ("{0,-14} arm {1,-4} exit {2}" -f $Name, $Arm, $code)
    $code
}

function Get-Mean($Values) { ($Values | Measure-Object -Average).Average }

# Frame times that VIrage does not sum up: frames 30% longer than the mean of the two beside them.
function Get-LongFrames([string]$Csv) {
    $dt = @(Get-Content -LiteralPath $Csv | Where-Object { $_ -notmatch '^\s*#' } | ConvertFrom-Csv | ForEach-Object { [double]::Parse($_.dt_ms, $inv) })
    $n = 0
    for ($i = 1; $i -lt $dt.Count - 1; $i++) { if ($dt[$i] -gt 1.3 * ($dt[$i - 1] + $dt[$i + 1]) / 2) { $n++ } }
    $n
}

# PresentMon's rows of one measured pass, by the performance counter.
function Get-Latency([object[]]$Rows, [double]$From, [double]$To) {
    $result = @{}
    if (-not $Rows) { return $result }
    $names = $Rows[0].PSObject.Properties.Name
    $clock = $names | Where-Object { $_ -match '^CPUStartQPC$' } | Select-Object -First 1
    if (-not $clock) { return $result }
    $in = @($Rows | Where-Object { $t = 0.0; [double]::TryParse($_.$clock, 'Float', $inv, [ref]$t) -and $t -ge $From -and $t -lt $To })
    foreach ($want in @{ display_latency_ms = '^(Ms)?DisplayLatency$'; pc_latency_ms = '^(Ms)?PCLatency$' }.GetEnumerator()) {
        $column = $names | Where-Object { $_ -match $want.Value } | Select-Object -First 1
        if (-not $column) { continue }
        $values = @(foreach ($r in $in) { $v = 0.0; if ([double]::TryParse($r.$column, 'Float', $inv, [ref]$v) -and $v -gt 0) { $v } })
        if ($values.Count -gt 100) { $result[$want.Key] = Get-Mean $values }
    }
    $result
}

function Read-Runs {
    foreach ($dir in Get-ChildItem $Out -Directory | Where-Object { $_.Name -match '^pair(\d+)-' } | Sort-Object Name) {
        $pair = [int]([regex]::Match($dir.Name, '^pair(\d+)-').Groups[1].Value)
        $about = Get-Content (Join-Path $dir.FullName 'run.json') -Raw | ConvertFrom-Json
        $rows = @()
        $csv = Join-Path $dir.FullName 'presentmon.csv'
        if (Test-Path $csv) { $rows = @(Import-Csv -LiteralPath $csv) }
        foreach ($file in Get-ChildItem $dir.FullName -Recurse -Filter 'run_*.json' | Sort-Object Name) {
            $doc = Get-Content $file.FullName -Raw | ConvertFrom-Json
            $pass = ($doc.notes | ForEach-Object { if ($_ -match 'pass (\d+)/\d+ of track') { $Matches[1] } } | Select-Object -First 1)
            $row = [ordered]@{
                pair = $pair; side = $dir.Name.Substring($dir.Name.Length - 1); arm = $about.arm; pass = "$(if ($pass) { $pass } else { 1 })"; valid = [bool]$doc.valid
                fg = $doc.frame_generation.fg_detected
                avg_fps = $doc.avg_fps; low_1pct_fps = $doc.low_1pct_avg_fps; p99_ms = $doc.p99_ms; worst_ms = $doc.worst_ms
                hitches_50ms = $doc.hitches_50ms; long_frames = $null; display_latency_ms = $null; pc_latency_ms = $null
            }
            $frames = [IO.Path]::ChangeExtension($file.FullName, '.csv')
            if (Test-Path $frames) { $row.long_frames = Get-LongFrames $frames }
            if ($null -ne $doc.run.capture_start_qpc_ticks) {
                $latency = Get-Latency $rows $doc.run.capture_start_qpc_ticks $doc.run.capture_end_qpc_ticks
                foreach ($k in $latency.Keys) { $row[$k] = $latency[$k] }
            }
            [pscustomobject]$row
        }
    }
}

# Two-sided 95% points of Student's t for 1 to 30 degrees of freedom.
$student = 12.706, 4.303, 3.182, 2.776, 2.571, 2.447, 2.365, 2.306, 2.262, 2.228, 2.201, 2.179, 2.160, 2.145, 2.131,
    2.120, 2.110, 2.101, 2.093, 2.086, 2.080, 2.074, 2.069, 2.064, 2.060, 2.056, 2.052, 2.048, 2.045, 2.042

# The margins of the test document, set before any run. share: part of arm A's mean; else in the metric's unit.
$metrics = @(
    @{ name = 'avg_fps'; good = 1; share = 0.01 }
    @{ name = 'low_1pct_fps'; good = 1; share = 0.03 }
    @{ name = 'p99_ms'; good = -1; share = 0.03 }
    @{ name = 'display_latency_ms'; good = -1; unit = 1.0 }
    @{ name = 'pc_latency_ms'; good = -1; unit = 1.0 }
    @{ name = 'long_frames'; good = -1 }
    @{ name = 'hitches_50ms'; good = -1 }
    @{ name = 'worst_ms'; good = -1 }
)

function Write-Report {
    $runs = @(Read-Runs)
    if (-not $runs) { throw "no VIrage run documents in $Out" }
    $runs | Export-Csv (Join-Path $Out 'runs.csv') -NoTypeInformation -Encoding UTF8
    $table = foreach ($pass in $runs.pass | Sort-Object -Unique) {
        foreach ($m in $metrics) {
            $name = $m.name
            $both = @(foreach ($g in $runs | Where-Object { $_.pass -eq $pass -and $_.valid -and $null -ne $_.$name } | Group-Object pair) {
                $x = @($g.Group | Where-Object side -eq 'a'); $y = @($g.Group | Where-Object side -eq 'b')
                if ($x -and $y) { [pscustomobject]@{ a = [double]$x[0].$name; b = [double]$y[0].$name } }
            })
            $n = $both.Count
            if (-not $n) { continue }
            $d = @($both | ForEach-Object { $_.b - $_.a })
            $mean = Get-Mean $d
            $half = $null
            if ($n -ge 2) {
                $sum = 0.0; foreach ($v in $d) { $sum += ($v - $mean) * ($v - $mean) }
                $half = $student[[math]::Min($n - 1, 30) - 1] * [math]::Sqrt($sum / ($n - 1) / $n)
            }
            $am = Get-Mean $both.a
            $margin = if ($m.share) { $m.share * $am } else { $m.unit }
            $verdict = if ($null -eq $margin) { 'shown only' }
                elseif ($n -lt 3) { 'TOO FEW PAIRS' }
                elseif (($mean - $half) -ge -$margin -and ($mean + $half) -le $margin) { 'SAME' }
                elseif ([math]::Abs($mean) -gt $margin -and [math]::Abs($mean) -gt $half) { if ($mean * $m.good -gt 0) { 'BETTER' } else { 'WORSE' } }
                else { 'NOT DECIDED' }
            [pscustomobject][ordered]@{
                pass = $pass; metric = $name; pairs = $n
                A = [math]::Round($am, 2); B = [math]::Round((Get-Mean $both.b), 2)
                B_minus_A = [math]::Round($mean, 3)
                ci95 = if ($null -ne $half) { "$([math]::Round($mean - $half, 3)) .. $([math]::Round($mean + $half, 3))" } else { '' }
                margin = if ($null -ne $margin) { [math]::Round($margin, 3) } else { '' }
                verdict = $verdict
            }
        }
    }
    $table | Export-Csv (Join-Path $Out 'summary.csv') -NoTypeInformation -Encoding UTF8
    $bad = @($runs | Where-Object { -not $_.valid })
    if ($bad) { Write-Host "$($bad.Count) run documents are not valid and were left out" }
    if ($FrameGeneration -eq 'off' -and @($runs | Where-Object fg -eq $true)) { Write-Host 'WARNING: frame generation was on in some runs' }
    Write-Host "A = $A, B = $B"
    $table | Format-Table -AutoSize | Out-String -Width 160 | Write-Host
}

function Write-Starts {
    $all = foreach ($dir in Get-ChildItem $Out -Directory | Where-Object { $_.Name -match '^start\d+' } | Sort-Object Name) {
        $about = Get-Content (Join-Path $dir.FullName 'run.json') -Raw | ConvertFrom-Json
        $log = Join-Path $dir.FullName 'play.log'
        $text = if (Test-Path $log) { Get-Content $log -Raw } else { '' }
        [pscustomobject][ordered]@{
            start = $dir.Name; arm = $about.arm; exit = $about.exit
            armed = $text -match 'frame pool wait on'
            saved = $text -match 'frame pools: a thread asked for memory before the set-up'
            stopped_at_31f50 = $text -match '(?i)\+0x0*31f50'
        }
    }
    $all | Export-Csv (Join-Path $Out 'starts.csv') -NoTypeInformation -Encoding UTF8
    $n = @($all).Count
    Write-Host ("{0} starts: {1} saved by the wait, {2} stopped at title+0x31f50, {3} with another exit than 0" -f $n,
        @($all | Where-Object saved).Count, @($all | Where-Object stopped_at_31f50).Count, @($all | Where-Object { "$($_.exit)" -ne '0' }).Count)
}

switch ($Mode) {
    'report' { if (Get-ChildItem $Out -Directory -Filter 'start*') { Write-Starts } else { Write-Report } }
    'starts' {
        Assert-Setup; Write-Machine
        for ($i = 1; $i -le $Starts; $i++) { $null = Invoke-Run $B ('start{0:d3}' -f $i) 'routes\city_30s_smoke.flight' 1 0 $false }
        Write-Starts
    }
    'ab' {
        if ($A -eq $B) { Write-Host 'A and B are the same arm: this measures the noise' }
        Assert-Setup
        if (-not $PresentMon -or -not (Test-Path $PresentMon)) { throw '-PresentMon <exe> is needed for the latency' }
        Write-Machine
        # Fills the shader and pipeline caches; not measured.
        $null = Invoke-Run $A 'prewarm' $Track 1 0 $false
        for ($i = 1; $i -le $Pairs; $i++) {
            $order = if ($i % 2) { @('a', $A), @('b', $B) } else { @('b', $B), @('a', $A) }
            foreach ($one in $order) { $null = Invoke-Run $one[1] ('pair{0:d2}-{1}' -f $i, $one[0]) $Track 1 0 $true }
        }
        Write-Report
    }
}
