#requires -Version 7
<#
.SYNOPSIS
  The level-1 audio gate: the replay must reproduce the port's audio oracle byte for byte, and its
  difference from the retail-derived reference is reported as drift.

.DESCRIPTION
  Issue #13's oracle. `--audio-trace` writes, every 600 ms of the replay (the same 36-tick cadence
  as `--route-trace`):

    tick  t_s  music  music_end  music_loop  music_vol  ambient  ambient_vol  sounds

  `music`/`music_end`/`music_loop` are `PlaySong`'s track range; `music_vol` is `SetMusicVol`'s
  current value (level 1's `01_SoundTrack.cog` fades it from a 0.1 s pulse). `ambient` is the
  sector's own `SOUND` loop (or a script's `SectorSound`). `sounds` lists every one-shot the window
  played as `wav@gain`, the gain being the mixer's attenuated volume.

  The gate checks five things:

    1. determinism — two replays of the same route produce identical traces;
    2. the committed port oracle — the replay matches `tools/parity/audiotrace/level1-audio-port.tsv`;
    2b. the one-shot oracle (issue #18) — `--audio-schedule` writes every played one-shot as
        `tick  time_s  wav  gain  volume  distance  forward  min_radius  max_radius  max_volume
        snd  event  source`: the replay's event list must match the committed
        `level1-audio-schedule.tsv`, every row must re-derive from the shipped `.snd` classes
        (`--audio-schedule-verify`, no replay), the trace's windows must carry exactly those events
        (`--audio-trace-vs-schedule`), and a copy with one event dropped, one added, one moved a
        600 ms window or one gain moved 0.25 must be rejected as missing/extra/mistimed/attenuated;
    3. self-check — a copy of the trace with one sound's gain moved 0.25 is **rejected**, and the
       comparator names it `attenuated` (`-Perturb` runs that check explicitly);
    4. retail drift — `--audio-compare` against `level1-audio-retail.tsv`, whose header documents
       the provenance of every column, and the door segment's fade against its retail reference.
       `--audio-compare` classifies each sound difference as missing, extra, mistimed or
       attenuated; a retail difference prints `DRIFT` and does not fail the gate.

  `BK_AUDIO_EPSILON` is the absolute tolerance for gains and volumes (default 0.02; this gate
  passes 0.12, two 0.1 s pulse steps, because the VM clock accumulates 1/60 s in f32 and a pulse
  boundary lands one frame either side of the model's 100 ms grid).

.EXAMPLE
  pwsh -File tools/parity/audio-gate.ps1
  pwsh -File tools/parity/audio-gate.ps1 -Perturb
#>
[CmdletBinding()]
param(
  [string]$Level = '01narshadda',
  [string]$Route = 'tools/parity/routes/level1-audio-route.tsv',
  [string]$PortFixture = 'tools/parity/audiotrace/level1-audio-port.tsv',
  [string]$ScheduleFixture = 'tools/parity/audiotrace/level1-audio-schedule.tsv',
  [string]$RetailFixture = 'tools/parity/audiotrace/level1-audio-retail.tsv',
  [string]$DoorRoute = 'tools/parity/routes/level1-audio-route-door.tsv',
  [string]$DoorPortFixture = 'tools/parity/audiotrace/level1-audio-door-port.tsv',
  [string]$DoorRetailFixture = 'tools/parity/audiotrace/level1-audio-door-retail.tsv',
  [string]$Out = 'target/parity/audiotrace',
  [double]$Epsilon = 0.12,
  [switch]$Perturb,
  [string]$Game = $env:BK_GAME
)

$ErrorActionPreference = 'Stop'
$Root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Set-Location $Root

function Resolve-PathUnderRoot([string]$Path) {
  if ([System.IO.Path]::IsPathRooted($Path)) { return $Path }
  Join-Path $Root $Path
}

$RoutePath = Resolve-PathUnderRoot $Route
$PortPath = Resolve-PathUnderRoot $PortFixture
$SchedulePath = Resolve-PathUnderRoot $ScheduleFixture
$RetailPath = Resolve-PathUnderRoot $RetailFixture
$DoorRoutePath = Resolve-PathUnderRoot $DoorRoute
$DoorPortPath = Resolve-PathUnderRoot $DoorPortFixture
$DoorRetailPath = Resolve-PathUnderRoot $DoorRetailFixture
$OutDir = Resolve-PathUnderRoot $Out
# The executable is cargo's own output, so a `CARGO_TARGET_DIR` in the environment cannot leave
# this gate replaying a `target\release` build of another tree.
$TargetDir = try { (& cargo metadata --no-deps --format-version 1 2>$null | ConvertFrom-Json).target_directory } catch { $null }
if (-not $TargetDir) { $TargetDir = Join-Path $Root 'target' }
$Exe = Join-Path $TargetDir 'release\bevi-knight.exe'

if (-not (Test-Path -LiteralPath $Exe)) {
  throw "missing $Exe; run cargo build --release first (the audio gate replays the port)"
}
# A build older than the newest source file replays another tree; refuse it here, not in a verdict.
$Sources = @(Get-ChildItem -LiteralPath (Join-Path $Root 'src') -Recurse -File) + @(Get-Item -LiteralPath (Join-Path $Root 'Cargo.toml'), (Join-Path $Root 'Cargo.lock') -ErrorAction SilentlyContinue)
$Newest = $Sources | Sort-Object LastWriteTimeUtc -Descending | Select-Object -First 1
$Built = (Get-Item -LiteralPath $Exe).LastWriteTimeUtc
if ($Built -lt $Newest.LastWriteTimeUtc) {
  throw ("stale build: {0} was written {1:u}; {2} is newer ({3:u}); run cargo build --release" -f $Exe, $Built, $Newest.FullName, $Newest.LastWriteTimeUtc)
}
# And the build must be this tree's: another checkout sharing cargo's target directory writes a
# newer executable of its own, which the time check above would pass.
$BuiltFrom = (& $Exe --build-id 2>$null | Select-Object -Last 1)
if ($LASTEXITCODE -ne 0 -or -not $BuiltFrom -or [System.IO.Path]::GetFullPath($BuiltFrom).TrimEnd('\', '/') -ine [System.IO.Path]::GetFullPath($Root).TrimEnd('\', '/')) {
  throw "foreign build: $Exe was built from '$BuiltFrom', not from '$Root'; run cargo build --release here"
}
Write-Host ("port: {0} (built {1:u})" -f $Exe, $Built)
if (-not (Test-Path -LiteralPath $PortPath)) {
  throw "missing the committed port fixture $PortPath"
}
if (-not (Test-Path -LiteralPath $RetailPath)) {
  throw "missing the retail-derived fixture $RetailPath"
}
if (-not (Test-Path -LiteralPath $SchedulePath)) {
  throw "missing the decomp-derived one-shot schedule $SchedulePath"
}
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

$runA = Join-Path $OutDir 'level1-audio-a.tsv'
$runB = Join-Path $OutDir 'level1-audio-b.tsv'
$log = Join-Path $OutDir 'level1-audio-port.log'

function Invoke-Replay([string]$Trace, [string]$Route = $RoutePath, [string]$Kind = 'trace') {
  if (Test-Path -LiteralPath $Trace) { Remove-Item -LiteralPath $Trace -Force }
  $env:BK_HEADLESS = '1'
  try {
    $flag = if ($Kind -eq 'schedule') { '--audio-schedule' } else { '--audio-trace' }
    $arguments = @('--start', $Level, '--replay', $Route, $flag, $Trace, '--mute')
    if ($Game) { $arguments = @('--game', $Game) + $arguments }
    & $Exe @arguments *> $log
  } finally {
    Remove-Item Env:BK_HEADLESS -ErrorAction SilentlyContinue
  }
  if (-not (Test-Path -LiteralPath $Trace)) { throw "the replay wrote no $Kind ($Trace); see $log" }
}

Write-Host 'audio gate: replaying the scripted route twice...'
Invoke-Replay $runA
Invoke-Replay $runB

$hashA = (Get-FileHash -LiteralPath $runA -Algorithm SHA256).Hash
$hashB = (Get-FileHash -LiteralPath $runB -Algorithm SHA256).Hash
if ($hashA -ne $hashB) {
  Write-Host "FAIL  determinism: two replays differ ($hashA vs $hashB)"
  exit 1
}
Write-Host ("PASS  determinism: two replays are identical ({0} rows)" -f ((Get-Content -LiteralPath $runA).Count - 1))

# 2. The committed oracle.
& $Exe --audio-compare $PortPath $runA
if ($LASTEXITCODE -ne 0) {
  Write-Host 'FAIL  the replay does not match the committed audio fixture (audio-compare above)'
  exit 1
}
Write-Host ("PASS  oracle: the replay matches {0}" -f $PortFixture)

# 2b. The one-shot oracle (issue #18). `--audio-schedule` writes the replay's event list: every
# one-shot with its engine time, wav, gain, and the engine call and shipped `.snd` row behind it.
# The gate checks it four ways:
#   * the replay's schedule matches the committed expected schedule;
#   * every event is re-derived from the shipped `.snd` classes with no replay
#     (`--audio-schedule-verify`);
#   * the trace's 600 ms windows carry exactly those events (`--audio-trace-vs-schedule`);
#   * a schedule with one event dropped, one added, one moved a window, or one gain moved 0.25 is
#     rejected, each naming its own class.
Write-Host 'audio gate: replaying the scripted route for its one-shot schedule...'
$schedule = Join-Path $OutDir 'level1-audio-schedule.tsv'
Invoke-Replay $schedule $RoutePath 'schedule'

& $Exe --audio-schedule-compare $SchedulePath $schedule
if ($LASTEXITCODE -ne 0) {
  Write-Host ("FAIL  one-shot oracle: the replay does not match {0}" -f $ScheduleFixture)
  exit 1
}
Write-Host ("PASS  one-shot oracle: the replay matches {0}" -f $ScheduleFixture)

$verifyArguments = @('--audio-schedule-verify', $SchedulePath)
if ($Game) { $verifyArguments = @('--game', $Game) + $verifyArguments }
& $Exe @verifyArguments
if ($LASTEXITCODE -ne 0) {
  Write-Host 'FAIL  one-shot oracle: the scheduled wav/gain does not follow from the shipped .snd classes'
  exit 1
}
Write-Host 'PASS  one-shot oracle: every event re-derives from the shipped .snd classes'

& $Exe --audio-trace-vs-schedule $runA $schedule
if ($LASTEXITCODE -ne 0) {
  Write-Host 'FAIL  one-shot oracle: the trace windows do not carry the scheduled events'
  exit 1
}
Write-Host 'PASS  one-shot oracle: the trace carries the scheduled events window by window'

# The four perturbations run against the replay's own schedule (the observed side), so each names
# what a broken mixer would do. The chosen row's wav does not recur within two shift windows
# (72 ticks), so a skipped, moved or quieter copy of it cannot be matched to a neighbour and the
# classification is unambiguous. Since the sound archive's landing and alert sounds play, every
# wav on the route recurs, so a once-only wav no longer exists to choose.
$scheduleLines = Get-Content -LiteralPath $schedule
$scheduleHeader = @($scheduleLines[0] -split "`t")
$scheduleBody = @($scheduleLines | Select-Object -Skip 1 | Where-Object { $_.Trim() -ne '' })
if ($scheduleBody.Count -eq 0) { throw 'the replay wrote an empty one-shot schedule' }
$tickColumn = [Array]::IndexOf($scheduleHeader, 'tick')
$timeColumn = [Array]::IndexOf($scheduleHeader, 'time_s')
$wavColumn = [Array]::IndexOf($scheduleHeader, 'wav')
$gainColumn = [Array]::IndexOf($scheduleHeader, 'gain')
foreach ($column in @($tickColumn, $timeColumn, $wavColumn, $gainColumn)) {
  if ($column -lt 0) { throw 'the one-shot schedule has no tick/time_s/wav/gain column' }
}
$uniqueIndex = -1
for ($i = 0; $i -lt $scheduleBody.Count -and $uniqueIndex -lt 0; $i++) {
  $cells = @($scheduleBody[$i] -split "`t")
  $name = $cells[$wavColumn].ToLowerInvariant()
  $tick = [int]$cells[$tickColumn]
  $isolated = $true
  for ($j = 0; $j -lt $scheduleBody.Count; $j++) {
    if ($j -eq $i) { continue }
    $other = @($scheduleBody[$j] -split "`t")
    if ($other[$wavColumn].ToLowerInvariant() -eq $name -and [Math]::Abs([int]$other[$tickColumn] - $tick) -le 72) {
      $isolated = $false
    }
  }
  if ($isolated) { $uniqueIndex = $i }
}
if ($uniqueIndex -lt 0) { throw 'every scheduled wav recurs within 72 ticks; the schedule cannot be perturbed unambiguously' }

function Save-Schedule([string]$Path, [string[]]$Rows) {
  Set-Content -LiteralPath $Path -Value (@($scheduleLines[0]) + $Rows) -Encoding utf8
}

function Assert-ScheduleRejected([string]$Path, [string]$Word, [string]$What) {
  $out = & $Exe --audio-schedule-compare $SchedulePath $Path 2>&1
  if ($LASTEXITCODE -eq 0) {
    Write-Host ("FAIL  self-check: {0} passed the one-shot comparator" -f $What)
    exit 1
  }
  if (-not (($out -join "`n") -match $Word)) {
    Write-Host ("FAIL  self-check: {0} was not reported as {1}" -f $What, $Word)
    $out | Write-Host
    exit 1
  }
  Write-Host ("PASS  self-check: {0} is rejected as {1}" -f $What, $Word.TrimEnd(':'))
}

$missingRows = @()
for ($i = 0; $i -lt $scheduleBody.Count; $i++) {
  if ($i -ne $uniqueIndex) { $missingRows += $scheduleBody[$i] }
}
$missingPath = Join-Path $OutDir 'level1-audio-schedule-missing.tsv'
Save-Schedule $missingPath $missingRows
Assert-ScheduleRejected $missingPath 'missing:' 'a skipped one-shot'

$extraCells = @($scheduleBody[$uniqueIndex] -split "`t")
$extraCells[$wavColumn] = 'zz-schedule-extra.wav'
$extraCells[$tickColumn] = [string]([int]$extraCells[$tickColumn] + 216)
$extraCells[$timeColumn] = ([double]$extraCells[$timeColumn] + 3.6).ToString('0.0000', [cultureinfo]::InvariantCulture)
$extraPath = Join-Path $OutDir 'level1-audio-schedule-extra.tsv'
Save-Schedule $extraPath (@($scheduleBody) + (($extraCells -join "`t")))
Assert-ScheduleRejected $extraPath 'extra:' 'a sound the route never played'

$shiftedCells = @($scheduleBody[$uniqueIndex] -split "`t")
$shiftedCells[$tickColumn] = [string]([int]$shiftedCells[$tickColumn] + 36)
$shiftedCells[$timeColumn] = ([double]$shiftedCells[$timeColumn] + 0.6).ToString('0.0000', [cultureinfo]::InvariantCulture)
$shiftedRows = @($scheduleBody)
$shiftedRows[$uniqueIndex] = ($shiftedCells -join "`t")
$shiftedPath = Join-Path $OutDir 'level1-audio-schedule-shifted.tsv'
Save-Schedule $shiftedPath $shiftedRows
Assert-ScheduleRejected $shiftedPath 'mistimed:' 'a one-shot one window late'

$quietCells = @($scheduleBody[$uniqueIndex] -split "`t")
$quietCells[$gainColumn] = ([double]$quietCells[$gainColumn] + 0.25).ToString('0.0000', [cultureinfo]::InvariantCulture)
$quietRows = @($scheduleBody)
$quietRows[$uniqueIndex] = ($quietCells -join "`t")
$quietPath = Join-Path $OutDir 'level1-audio-schedule-attenuated.tsv'
Save-Schedule $quietPath $quietRows
Assert-ScheduleRejected $quietPath 'attenuated:' 'a one-shot moved 0.25 in gain'

Write-Host ("PASS  one-shot oracle: {0} event(s), every failure class rejected" -f $scheduleBody.Count)

# 3. The comparator must reject a trace whose mix changed. Move the gain of the first recorded
# sound by 0.25: that is an attenuation difference, and the comparator must call it one.
$perturbed = Join-Path $OutDir 'level1-audio-perturbed.tsv'
$lines = Get-Content -LiteralPath $runA
$header = @($lines[0] -split "`t")
$soundsColumn = [Array]::IndexOf($header, 'sounds')
if ($soundsColumn -lt 0) { throw 'the audio trace has no sounds column' }
$rows = New-Object System.Collections.Generic.List[string]
$rows.Add($lines[0])
$moved = $false
foreach ($line in $lines | Select-Object -Skip 1) {
  $cells = @($line -split "`t")
  if (-not $moved -and $cells[$soundsColumn]) {
    $entries = @($cells[$soundsColumn] -split ' ')
    $parts = @($entries[0] -split '@')
    if ($parts.Count -eq 2) {
      $gain = ([double]$parts[1] + 0.25).ToString('0.000', [cultureinfo]::InvariantCulture)
      $entries[0] = '{0}@{1}' -f $parts[0], $gain
      $cells[$soundsColumn] = $entries -join ' '
      $moved = $true
    }
  }
  $rows.Add(($cells -join "`t"))
}
if (-not $moved) { throw 'the replay played no sound; the audio trace cannot be perturbed' }
Set-Content -LiteralPath $perturbed -Value $rows -Encoding utf8

$perturbOut = & $Exe --audio-compare $PortPath $perturbed 2>&1
if ($LASTEXITCODE -eq 0) {
  Write-Host 'FAIL  self-check: a sound moved by 0.25 in gain passed the comparator'
  exit 1
}
if (-not ($perturbOut -join "`n") -match 'attenuated') {
  Write-Host 'FAIL  self-check: the changed sound was not reported as attenuated'
  $perturbOut | Write-Host
  exit 1
}
Write-Host 'PASS  self-check: a sound moved by 0.25 in gain is rejected as attenuated'
if ($Perturb) {
  Write-Host 'audio gate: the perturbed trace failed and the unmodified trace passed, as required'
}

# 4. Retail: the scripted route's audio state against the retail-derived reference. A retail
#    comparison reports drift and does not fail the gate (docs/porting-roadmap.md, "Rules for the
#    next agent or contributor"): the decomp decides, and each drift is explained in the log.
$drifts = 0
$env:BK_AUDIO_EPSILON = $Epsilon.ToString([cultureinfo]::InvariantCulture)
try {
  & $Exe --audio-compare $RetailPath $runA
  $retailOk = $LASTEXITCODE -eq 0
} finally {
  Remove-Item Env:BK_AUDIO_EPSILON -ErrorAction SilentlyContinue
}
if ($retailOk) {
  Write-Host ("PASS  retail: the replay matches {0} within {1}" -f $RetailFixture, $Epsilon)
} else {
  Write-Host ("DRIFT retail: the replay differs from {0} (audio-compare above; reported, not failed)" -f $RetailFixture)
  $drifts++
}

# 5. The bar doorway on its own: a fresh process for each side, because retail's body wedges on the
#    elevator leaf when the four-leg process reaches the door. The fade's *authored* values are
#    compared event-aligned: the port reaches the crossing one 600 ms sample earlier than retail
#    (walk acceleration differs, movement parity's domain), so the first non-zero sample of each
#    side anchors the pair and the phase is reported rather than hidden.
Write-Host 'audio gate: replaying the fresh-process door segment twice...'
$doorA = Join-Path $OutDir 'level1-audio-door-a.tsv'
$doorB = Join-Path $OutDir 'level1-audio-door-b.tsv'
Invoke-Replay $doorA -Route $DoorRoutePath
Invoke-Replay $doorB -Route $DoorRoutePath
$doorHashA = (Get-FileHash -LiteralPath $doorA -Algorithm SHA256).Hash
$doorHashB = (Get-FileHash -LiteralPath $doorB -Algorithm SHA256).Hash
if ($doorHashA -ne $doorHashB) {
  Write-Host "FAIL  door determinism: two replays differ ($doorHashA vs $doorHashB)"
  exit 1
}
Write-Host 'PASS  door determinism: two replays are identical'

$doorOracle = & $Exe --audio-compare $DoorPortPath $doorA 2>&1
if ($LASTEXITCODE -ne 0) {
  Write-Host 'FAIL  door oracle: the replay differs from the committed door trace'
  $doorOracle | Write-Host
  exit 1
}
Write-Host 'PASS  door oracle: the replay matches tools/parity/audiotrace/level1-audio-door-port.tsv'

function Read-MusicVol([string]$Path) {
  $rows = @()
  $first = $null
  foreach ($line in (Get-Content -LiteralPath $Path)) {
    if ($line.TrimStart().StartsWith('#')) { continue }
    $cells = $line -split "`t"
    if ($cells[0] -eq 'tick') { continue }
    $value = [double]$cells[5]
    if ($null -eq $first) { $first = $value }
    $rows += [pscustomobject]@{ Tick = [int]$cells[0]; Value = $value }
  }
  return ,@($rows, $first)
}
$expected = Read-MusicVol $DoorRetailPath
$actual = Read-MusicVol $doorA
$expectedRows = $expected[0]; $expectedStart = $expected[1]
$actualRows = $actual[0]; $actualStart = $actual[1]
$expectedFrom = @($expectedRows | Where-Object { $_.Value -ne $expectedStart })
$actualFrom = @($actualRows | Where-Object { $_.Value -ne $actualStart })
if ($expectedFrom.Count -eq 0) { Write-Host 'FAIL  door fade: the retail reference shows no fade'; exit 1 }
if ($actualFrom.Count -eq 0) { Write-Host 'FAIL  door fade: the replay shows no fade'; exit 1 }
$pairs = [math]::Min($expectedFrom.Count, $actualFrom.Count)
if ($pairs -lt 2) { Write-Host 'FAIL  door fade: fewer than two aligned samples'; exit 1 }
$worst = 0.0
for ($i = 0; $i -lt $pairs; $i++) {
  $delta = [math]::Abs($expectedFrom[$i].Value - $actualFrom[$i].Value)
  if ($delta -gt $worst) { $worst = $delta }
}
$phase = $actualFrom[0].Tick - $expectedFrom[0].Tick
if ($worst -gt $Epsilon) {
  Write-Host ("DRIFT door fade: {0} aligned sample(s), worst delta {1:F3} > {2}, phase {3} tick(s) (reported, not failed)" -f $pairs, $worst, $Epsilon, $phase)
  $drifts++
} else {
  Write-Host ("PASS  door fade: {0} aligned sample(s) within {1} (worst delta {2:F3}); phase {3} tick(s) — the port crosses one sample earlier, movement acceleration only" -f $pairs, $Epsilon, $worst, $phase)
}

Write-Host ("audio gate: {0} drift(s), 0 failure(s)" -f $drifts)
exit 0
