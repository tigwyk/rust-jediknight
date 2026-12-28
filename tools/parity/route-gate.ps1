#requires -Version 7
<#
.SYNOPSIS
  A level's scripted-route gate: the port's fixed-step replay must be deterministic, must carry its
  own evidence, and must match the committed route trace. The level is a manifest (issue #24).

.DESCRIPTION
  Issue #8's oracle, extended by #15 to level 1's own exit and made data-driven by #24. A manifest
  (`tools/parity/routes/<level>-manifest.tsv`; the level-1 file's header documents every key) names
  the level, its input plan, the cog variables and events the trace watches, the exit evidence, the
  port oracle, an optional retail prefix, the provenance file and the prerequisite gates. This
  script and the app hold no level literal: the replay reads the manifest for its trace columns
  (`--route-manifest`) and the comparator reads it for the event columns (`--route-compare`).

  The replay writes `tick t_s x y z sector vel_x vel_y vel_z health shields`, the manifest's
  watched cog variables and latched events, and the mixer's audio state every 600 ms (36 ticks).

  The gate checks eight things:

    1. determinism — the same script replayed twice produces byte-identical traces (retail and port
       must produce the same trace from the same inputs, so the port's own repeatability is a
       precondition);
    2. engine time (issue #17) — every sample carries the engine clock: its `t_s` is its tick at the
       pinned step, the position delta of each window is exactly velocity × engine time, and the only
       windows exempt from that identity are the plan's own `warp` rows (the leg boundaries). A warp
       inside a leg would be a zero-velocity jump the plan does not name and fails; every plan warp
       must land on a sample row, so a boundary cannot hide between samples. The comparator grades
       `t_s` as an identity, so a replay running its body on a fitted capture clock fails here
       instead of hiding inside the position epsilon; a retail prefix's rows must name these same
       instants;
    3. the route's own evidence — the plan never sends the removed synthetic `switch`; for each
       manifest `use <thing>` the plan presses use and the replay's use trace names that linked
       thing; an `after_use` event is shut at and before the first use tick and latched after it; a
       `cross` row's axis passes its value after its event latched (the body walked through); and
       every `final` column carries its value on the last row;
    4. the committed oracle — a replay matches the manifest's `port` fixture field for field, event
       columns included on **every** row (the oracle and the replay share the port's fixed grid, so
       an early latch fails); a retail prefix in check 6 keeps the last-row-only event grade;
    5. self-check — a copy of the trace with one position moved 0.25 units is **rejected** by the
       comparator, so the gate is known to fail on a perturbed trace and pass on the unmodified one.
       `-Perturb` runs that check; the gate's normal run compares the unmodified trace;
    6. retail drift — when the manifest names a `retail` prefix, the replay is compared with it at the
       **epsilon the fixture states** (`# epsilon <units>` in its header), over the rows before the
       plan's warp the manifest names (the port-only segment starts there). Sectors stay exact inside
       the comparator. A difference prints `DRIFT` and does **not** fail the gate: the decomp is the
       spec, and the frozen capture is a regression signal to read against it. A level without a
       retail prefix says so (`SKIP`); its port oracle is port-side evidence, not parity;
    7. mechanic provenance — the manifest's `provenance` file names the engine function and address
       behind every mechanic its `mechanics` row lists. A row still on re-derived code must name its
       deviation-ledger entry, and an entry the ledger does not carry fails;
    8. the prerequisite gates — each manifest `prereq` gate must pass. `-SkipPrereqs` skips them for
       iteration and the verdict then does not cover them.

  Before 2-5, every field of the traces must be present: the comparator skips a `-`, so a required
  health, shield or cog column left as `-` would measure parity for the position columns only and
  pass. The gate rejects any `-` in the replay and in the retail prefix.

  **Coverage is the fixture's own.** Level 1's frozen retail capture was taken before #15: it has no
  event columns and its rows stop at tick 684, the door leg's stop pose. The exit segment's first row
  is the port-only `exit_door` warp at that same tick, so the comparator grades exactly the columns
  that fixture's header carries and the rows **strictly before** the warp. Nothing here needs a new
  retail capture, and no tolerance is widened.

  Both sides capture with the AI **off**: the replay passes `--no-ai` (a capture switch that
  requires `--replay`), and `retail-capture.ps1 -RouteWalk` sets the `-devMode` toggles
  `disableai on` and `noaishots on`. The route's subject is movement and cog state; combat parity has
  its own gate (level 1's door encounter, a prerequisite in its manifest).

  `-Epsilon` overrides the fixture's stated value for an experiment; the gate's verdict is the
  fixture's.

.EXAMPLE
  pwsh -File tools/parity/route-gate.ps1
  pwsh -File tools/parity/route-gate.ps1 -Manifest tools/parity/routes/level2-manifest.tsv
  pwsh -File tools/parity/route-gate.ps1 -Perturb
  pwsh -File tools/parity/route-gate.ps1 -Epsilon 0.5
#>
[CmdletBinding()]
param(
  [string]$Manifest = 'tools/parity/routes/level1-manifest.tsv',
  [string]$Out = 'target/parity/routetrace',
  # 0 means "use the epsilon the retail fixture states in its header".
  [double]$Epsilon = 0,
  [switch]$Perturb,
  # Skip the prerequisite gates (iteration only; the verdict then omits them).
  [switch]$SkipPrereqs
)

$ErrorActionPreference = 'Stop'
$Root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Set-Location $Root

function Resolve-PathUnderRoot([string]$Path) {
  if ([System.IO.Path]::IsPathRooted($Path)) { return $Path }
  Join-Path $Root $Path
}

# The manifest's gate rows. The app reads the same file for `watch`/`latch`/`bin`/`level_end` and
# refuses a key neither side knows, so a typo fails the replay instead of dropping a check.
function Read-RouteManifest([string]$Path) {
  $m = [pscustomobject]@{
    Level = $null; Plan = $null; Port = $null; Retail = $null; RetailWarp = $null; Provenance = $null
    Mechanics = @(); Prereqs = @(); Uses = @(); AfterUse = $null; Cross = $null; Finals = @(); Ai = 'off'
  }
  foreach ($line in Get-Content -LiteralPath $Path) {
    if ($line -match '^\s*(#|$)') { continue }
    $f = @($line -split "`t" | ForEach-Object { $_.Trim() } | Where-Object { $_ -ne '' })
    switch ($f[0]) {
      'level' { $m.Level = $f[1] }
      'plan' { $m.Plan = $f[1] }
      'port' { $m.Port = $f[1] }
      'retail' { $m.Retail = $f[1]; $m.RetailWarp = $f[2] }
      'provenance' { $m.Provenance = $f[1] }
      'mechanics' { $m.Mechanics = @($f | Select-Object -Skip 1) }
      'prereq' { $m.Prereqs += $f[1] }
      # `use <thing>`, or `use surface <n>` for a switch face: the use key reaches both (`UseHit`).
      'use' { if ($f.Count -ge 3 -and $f[1] -eq 'surface') { $m.Uses += "surface $($f[2])" } else { $m.Uses += $f[1] } }
      'after_use' { $m.AfterUse = $f[1] }
      'cross' { $m.Cross = [pscustomobject]@{ Column = $f[1]; Axis = $f[2]; Value = [double]$f[3]; Text = $f[3] } }
      'final' { $m.Finals += [pscustomobject]@{ Column = $f[1]; Value = $f[2] } }
      # `ai on`: a fight plan replays with the actors awake; every other plan runs `--no-ai`.
      'ai' { $m.Ai = $f[1] }
    }
  }
  foreach ($key in 'Level', 'Plan', 'Port', 'Provenance') {
    if (-not $m.$key) { throw ("{0} names no '{1}' row" -f $Path, $key.ToLowerInvariant()) }
  }
  if ($m.Retail -and -not $m.RetailWarp) { throw "$Path's 'retail' row names no warp where the port-only segment starts" }
  if ($m.Mechanics.Count -eq 0) { throw "$Path names no 'mechanics' row" }
  if ($m.Cross -and $m.Cross.Axis -notin 'x', 'y', 'z') { throw "$Path's 'cross' axis must be x, y or z" }
  return $m
}

$ManifestPath = Resolve-PathUnderRoot $Manifest
if (-not (Test-Path -LiteralPath $ManifestPath)) { throw "missing the route manifest $ManifestPath" }
$man = Read-RouteManifest $ManifestPath
# `level1-manifest.tsv` -> `level1`: the name of every file this run writes.
$Name = [System.IO.Path]::GetFileNameWithoutExtension($ManifestPath) -replace '-manifest$', ''
$RoutePath = Resolve-PathUnderRoot $man.Plan
$PortPath = Resolve-PathUnderRoot $man.Port
$RetailPath = if ($man.Retail) { Resolve-PathUnderRoot $man.Retail } else { $null }
$OutDir = Resolve-PathUnderRoot $Out
# The executable is cargo's own output, so a `CARGO_TARGET_DIR` in the environment cannot leave
# this gate replaying a `target\release` build of another tree.
$TargetDir = try { (& cargo metadata --no-deps --format-version 1 2>$null | ConvertFrom-Json).target_directory } catch { $null }
if (-not $TargetDir) { $TargetDir = Join-Path $Root 'target' }
$Exe = Join-Path $TargetDir 'release\bevi-knight.exe'

if (-not (Test-Path -LiteralPath $Exe)) {
  throw "missing $Exe; run cargo build --release first (the route gate replays the port)"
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
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

$runA = Join-Path $OutDir "$Name-route-a.tsv"
$runB = Join-Path $OutDir "$Name-route-b.tsv"
$log = Join-Path $OutDir "$Name-route-port.log"

function Invoke-Replay([string]$Trace) {
  if (Test-Path -LiteralPath $Trace) { Remove-Item -LiteralPath $Trace -Force }
  $env:BK_HEADLESS = '1'
  # `BK_USE_TRACE=1` makes the use key name the linked thing it activated (`use: activated thing N`).
  # The evidence checks below require that line for each manifest `use` thing: a plan that reached
  # the cog state some other way cannot produce it.
  $env:BK_USE_TRACE = '1'
  # `--no-ai`: the route measures movement, not combat. Retail runs the same route under its
  # `-devMode` `disableai` (see `retail-capture.ps1 -RouteWalk`), so both sides fight nothing. A
  # fight plan (`ai on`) has no retail side and replays with the actors awake.
  # (A one-element array unrolls to a string, and splatting a string passes its characters.)
  $replayArgs = @('--start', $man.Level, '--replay', $RoutePath, '--route-trace', $Trace, '--route-manifest', $ManifestPath)
  if ($man.Ai -ne 'on') { $replayArgs += '--no-ai' }
  $replayArgs += '--mute'
  try {
    & $Exe @replayArgs *> $log
    $script:ReplayExit = $LASTEXITCODE
  } finally {
    Remove-Item Env:BK_HEADLESS -ErrorAction SilentlyContinue
    Remove-Item Env:BK_USE_TRACE -ErrorAction SilentlyContinue
  }
  # A replay that ends before its last tick (three in one batch: 06bbarons, 09fuelstation, 19a's
  # switch plans) shows only as a determinism failure; its exit code says whether it crashed.
  if ($script:ReplayExit -ne 0) { throw "the replay exited with code $script:ReplayExit before its trace was complete ($Trace); see $log" }
  if (-not (Test-Path -LiteralPath $Trace)) { throw "the replay wrote no trace ($Trace); see $log" }
}

Write-Host ("route gate: replaying {0}'s scripted route twice..." -f $man.Level)
Invoke-Replay $runA
Invoke-Replay $runB

$hashA = (Get-FileHash -LiteralPath $runA -Algorithm SHA256).Hash
$hashB = (Get-FileHash -LiteralPath $runB -Algorithm SHA256).Hash
if ($hashA -ne $hashB) {
  Write-Host "FAIL  determinism: two replays differ ($hashA vs $hashB)"
  exit 1
}
Write-Host ("PASS  determinism: two replays are identical ({0} rows)" -f ((Get-Content -LiteralPath $runA).Count - 1))

# 1b. Required fields. A `-` is a field the comparator would skip, so the gate rejects it before any
# comparison: leaving a bar or a watched cog `-` would measure parity for the position columns only
# (issue #8 shipped that way).
function Find-MissingField([string]$Path) {
  $header = $null
  $lineNo = 0
  foreach ($line in Get-Content -LiteralPath $Path) {
    $lineNo++
    if ($line -match '^\s*(#|$)') { continue }
    $cells = @($line -split "`t")
    if (-not $header) { $header = $cells; continue }
    for ($i = 1; $i -lt $header.Count -and $i -lt $cells.Count; $i++) {
      if ($cells[$i] -eq '-') { return ("line {0}, column '{1}'" -f $lineNo, $header[$i]) }
    }
  }
  return $null
}
if ($RetailPath) {
  if (-not (Test-Path -LiteralPath $RetailPath)) {
    Write-Host "FAIL  retail: missing $RetailPath"
    exit 1
  }
  $retailMissing = Find-MissingField $RetailPath
  if ($retailMissing) {
    Write-Host ("FAIL  retail: {0} leaves a required field as '-' ({1})" -f $man.Retail, $retailMissing)
    exit 1
  }
}
$portMissing = Find-MissingField $runA
if ($portMissing) {
  Write-Host ("FAIL  port: the replay leaves a required field as '-' ({0})" -f $portMissing)
  exit 1
}
Write-Host ('PASS  required fields: every column is recorded in the replay{0}' -f $(if ($RetailPath) { ' and the retail prefix' } else { '' }))

# 1c. The route's own evidence. A door opens through the player's own use binding, not a synthetic
# `activate`: the plan never sends the removed `switch`, presses use at least once per manifest `use`
# thing, and the replay's own use trace names each linked thing. A shortcut that set the cog state
# cannot produce those lines.
$planTicks = 0
$planUses = New-Object System.Collections.Generic.List[int]
$planWarps = New-Object System.Collections.Generic.List[int]
$planSwitch = $false
foreach ($line in Get-Content -LiteralPath $RoutePath) {
  if ($line -match '^\s*(#|$)') { continue }
  $f = $line -split "`t"
  switch ($f[0]) {
    'input' { $planTicks += [int]$f[1] }
    'wait' { $planTicks += [int]$f[1] }
    'use' { $planUses.Add($planTicks) }
    # `fire` presses for a tick; `fire <ticks>` holds the trigger for that many.
    'fire' { if ($f.Count -gt 1) { $planTicks += [int]$f[1] } }
    'warp' { $planWarps.Add($planTicks) }
    'switch' { $planSwitch = $true }
  }
}
if ($planSwitch) {
  Write-Host 'FAIL  anti-synthetic: the plan contains a `switch` row (the removed synthetic activate)'
  exit 1
}
if ($planUses.Count -lt $man.Uses.Count) {
  Write-Host ('FAIL  anti-synthetic: the plan has {0} use row(s); the manifest names {1} thing(s) the player must use' -f $planUses.Count, $man.Uses.Count)
  exit 1
}
$logText = Get-Content -LiteralPath $log -Raw
foreach ($thing in $man.Uses) {
  $needle = if ($thing -like 'surface *') { "use: activated $thing" } else { "use: activated thing $thing" }
  if ($logText -notmatch ([regex]::Escape($needle) + '(\D|$)')) {
    Write-Host ("FAIL  anti-synthetic: the replay log has no '{0}' line; the target was not used through the use key" -f $needle)
    exit 1
  }
}
$traceLines = @(Get-Content -LiteralPath $runA | Where-Object { $_ -notmatch '^\s*(#|$)' })
$traceHeader = @($traceLines[0] -split "`t")
$tickCol = [Array]::IndexOf($traceHeader, 'tick')
$yCol = [Array]::IndexOf($traceHeader, 'y')
function Get-Column([string]$Column) {
  $index = [Array]::IndexOf($traceHeader, $Column)
  if ($index -lt 0) {
    Write-Host ("FAIL  evidence: the trace has no '{0}' column (check the manifest's watch/latch/bin/level_end rows)" -f $Column)
    exit 1
  }
  return $index
}
$afterCol = if ($man.AfterUse) { Get-Column $man.AfterUse } else { -1 }
if ($man.AfterUse -and $planUses.Count -eq 0) {
  Write-Host ("FAIL  evidence: '{0}' must latch after a use, but the plan has no use row" -f $man.AfterUse)
  exit 1
}
$crossCol = if ($man.Cross) { Get-Column $man.Cross.Column } else { -1 }
$crossAxis = if ($man.Cross) { Get-Column $man.Cross.Axis } else { -1 }
$finalCols = @($man.Finals | ForEach-Object { Get-Column $_.Column })
$firstUse = if ($planUses.Count -gt 0) { $planUses[0] } else { -1 }
$sawOpen = $false
$sawCross = $false
$lastCells = $null
foreach ($line in $traceLines | Select-Object -Skip 1) {
  $cells = @($line -split "`t")
  $lastCells = $cells
  if ($afterCol -ge 0) {
    # The use-tick row is sampled before the key press, so it must also read shut; every row strictly
    # before it must be shut. A synthetic trigger that set the cog state early shows `1` at or before
    # the use tick and fails here.
    if ([int]$cells[$tickCol] -le $firstUse -and $cells[$afterCol] -ne '0') {
      Write-Host ("FAIL  anti-synthetic: {0} is {1} at tick {2}, at or before the use tick {3}" -f $man.AfterUse, $cells[$afterCol], $cells[$tickCol], $firstUse)
      exit 1
    }
    if ($cells[$afterCol] -eq '1') { $sawOpen = $true }
  }
  # The crossing: after the event latched, the body passes the value on the axis, so the player walked
  # through the opening instead of warping past it.
  if ($crossCol -ge 0 -and [int]$cells[$tickCol] -gt $firstUse -and $cells[$crossCol] -eq '1' -and [double]$cells[$crossAxis] -gt $man.Cross.Value) {
    $sawCross = $true
  }
}
if ($afterCol -ge 0 -and -not $sawOpen) {
  Write-Host ("FAIL  anti-synthetic: {0} never latched" -f $man.AfterUse)
  exit 1
}
if ($crossCol -ge 0 -and -not $sawCross) {
  Write-Host ("FAIL  crossing: no sampled row past {0} {1} after {2} latched" -f $man.Cross.Axis, $man.Cross.Text, $man.Cross.Column)
  exit 1
}
for ($k = 0; $k -lt $man.Finals.Count; $k++) {
  # A `level_end` final is `sithMain_SetEndLevel`'s never-cleared latch (`0x4c4bf0`): a run that stops
  # before the level's script calls `jkEndLevel` fails here, which is why a plan's trailing `wait`
  # outlasts the script's own sleep.
  if ($lastCells[$finalCols[$k]] -ne $man.Finals[$k].Value) {
    Write-Host ("FAIL  final: the last row records {0} {1}, not {2}" -f $man.Finals[$k].Column, $lastCells[$finalCols[$k]], $man.Finals[$k].Value)
    exit 1
  }
}
if ($man.Uses.Count -gt 0) {
  Write-Host ("PASS  anti-synthetic: the plan uses the player key, never ``switch``, and the replay names {0}" -f ($man.Uses -join ' and '))
} else {
  Write-Host 'PASS  anti-synthetic: the plan never sends `switch`'
}
$evidence = @()
if ($man.AfterUse) { $evidence += ('{0} latched after the recorded use' -f $man.AfterUse) }
if ($man.Cross) { $evidence += ('the body passed {0} {1} after {2} latched' -f $man.Cross.Axis, $man.Cross.Text, $man.Cross.Column) }
if ($man.Finals.Count -gt 0) { $evidence += ('final ' + (($man.Finals | ForEach-Object { '{0} = {1}' -f $_.Column, $_.Value }) -join ', ')) }
if ($evidence.Count -gt 0) {
  Write-Host ('PASS  events: ' + ($evidence -join '; '))
}

# 1d. Full route coverage and the audio state at every sample (issue #14 AC1/AC3). The trace must
# span the plan from spawn to the final tick (so the extended tail really ran), and it must carry the
# mixer columns. A `-` in any cell was rejected above.
$expectedRows = [int][math]::Floor($planTicks / 36) + 1
# The plan need not end on a sample boundary (the trailing `wait` is a margin), so the last row is
# the last multiple of 36 at or before the plan's final tick.
$expectedLastTick = [int][math]::Floor($planTicks / 36) * 36
$rowCount = $traceLines.Count - 1
if ($rowCount -ne $expectedRows) {
  Write-Host ("FAIL  coverage: the route plan is {0} tick(s), so its {1}-tick samples are {2}; the trace has {3}" -f $planTicks, 36, $expectedRows, $rowCount)
  exit 1
}
if ([int]$lastCells[$tickCol] -ne $expectedLastTick) {
  Write-Host ("FAIL  coverage: the trace's last sample is tick {0}, not the plan's last sample {1} (plan ends at {2})" -f $lastCells[$tickCol], $expectedLastTick, $planTicks)
  exit 1
}
$audioColumns = @('music', 'music_end', 'music_loop', 'music_vol', 'ambient', 'ambient_vol', 'sounds')
$missingAudio = @($audioColumns | Where-Object { $traceHeader -notcontains $_ })
if ($missingAudio.Count -gt 0) {
  Write-Host ("FAIL  audio: the route trace has no {0} column(s)" -f ($missingAudio -join ', '))
  exit 1
}
Write-Host ("PASS  coverage: {0} sample(s) over ticks 0..{1} (the whole plan, {2} ticks)" -f $rowCount, $expectedLastTick, $planTicks)
Write-Host 'PASS  audio: every sample carries the song, its volume, the audible loop and the window''s one-shots'

# 1e. Engine time (issue #17). Every sample carries the engine clock, and that clock is the one the
# body moved on:
#   * the row's `t_s` is its tick at the pinned step (36 ticks = 0.6000 s of engine time), so a
#     replay that ran its body on a fitted capture clock records a different instant and fails;
#   * on every window, the position delta is exactly velocity x engine time — the trace is its own
#     proof that the clock moved the body;
#   * the only windows that are exempt are the leg boundaries, and those are the plan's own `warp`
#     rows. A warp inside a leg is a row the plan does not name, so its zero-velocity jump fails the
#     identity: no warp can cover an intra-leg timing gap;
#   * every plan warp lands on a sample row, so a boundary can never hide between two samples.
#   * a retail prefix's rows sit at these same engine instants (the retail half of AC1).
$t_sCol = [Array]::IndexOf($traceHeader, 't_s')
$xCol = [Array]::IndexOf($traceHeader, 'x')
$zCol = [Array]::IndexOf($traceHeader, 'z')
$velCols = @(0, 1, 2) | ForEach-Object { [Array]::IndexOf($traceHeader, @('vel_x', 'vel_y', 'vel_z')[$_]) }
$xyzCols = @($xCol, $yCol, $zCol)
if ($t_sCol -lt 0 -or @($xyzCols | Where-Object { $_ -lt 0 }).Count -gt 0 -or @($velCols | Where-Object { $_ -lt 0 }).Count -gt 0) {
  Write-Host 'FAIL  engine clock: the trace has no t_s/x/y/z/vel_x/vel_y/vel_z column'
  exit 1
}
$warpRows = @{}
foreach ($warpTick in $planWarps) {
  if ($warpTick % 36 -ne 0) {
    Write-Host ("FAIL  engine clock: the plan's warp at tick {0} is not on a sample row, so its gap would be invisible" -f $warpTick)
    exit 1
  }
  $warpRows[$warpTick] = $true
}
# The clock check is arithmetic over the trace, so it is a function and it is its own self-check:
# a trace with one row's position moved (the same 0.25 units the comparator's self-check uses, and
# the signature of a warp the plan does not name) must fail it.
function Test-EngineClock([string[]]$Lines, [hashtable]$BoundaryRows) {
  # Tick 0 is the first leg's start (the plan's opening `warp`), so it is a boundary even though no
  # window precedes it.
  $result = [pscustomobject]@{
    Error = $null
    Checked = 0
    Boundaries = if ($BoundaryRows.ContainsKey(0)) { 1 } else { 0 }
  }
  $prev = $null
  $prevTs = 0.0
  foreach ($line in $Lines | Select-Object -Skip 1) {
    $cells = @($line -split "`t")
    $tick = [int]$cells[$tickCol]
    $t_s = [double]$cells[$t_sCol]
    $grid = $tick / 60.0
    if ([math]::Abs($t_s - $grid) -gt 0.00005) {
      $result.Error = "tick $tick was sampled at $($t_s.ToString('N4', [cultureinfo]::InvariantCulture)) s, not the engine's own $($grid.ToString('N4', [cultureinfo]::InvariantCulture)) s"
      return $result
    }
    if ($null -ne $prev) {
      $window = $t_s - $prevTs
      if ($window -le 0) {
        $result.Error = "tick $tick does not advance the clock past $($prevTs.ToString('N4', [cultureinfo]::InvariantCulture)) s"
        return $result
      }
      if ($BoundaryRows.ContainsKey($tick)) {
        $result.Boundaries++
      } else {
        for ($axis = 0; $axis -lt 3; $axis++) {
          $moved = [double]$cells[$xyzCols[$axis]] - [double]$prev[$xyzCols[$axis]]
          $want = [double]$cells[$velCols[$axis]] * $window
          if ([math]::Abs($moved - $want) -gt 0.002) {
            $axisName = @('x', 'y', 'z')[$axis]
            $result.Error = "tick $tick $axisName moved $($moved.ToString('N4', [cultureinfo]::InvariantCulture)) but its velocity says $($want.ToString('N4', [cultureinfo]::InvariantCulture)); only a plan warp may jump inside the trace"
            return $result
          }
        }
      }
    }
    $prev = $cells
    $prevTs = $t_s
    $result.Checked++
  }
  return $result
}

$clock = Test-EngineClock $traceLines $warpRows
if ($clock.Error) {
  Write-Host ("FAIL  engine clock: {0}" -f $clock.Error)
  exit 1
}
if ($clock.Boundaries -ne $planWarps.Count) {
  Write-Host ("FAIL  engine clock: the trace has {0} leg boundary row(s) but the plan names {1} warp(s)" -f $clock.Boundaries, $planWarps.Count)
  exit 1
}
$clockMoved = New-Object System.Collections.Generic.List[string]
$clockMoved.Add($traceLines[0])
$movedOnce = $false
foreach ($line in $traceLines | Select-Object -Skip 1) {
  $cells = @($line -split "`t")
  if (-not $movedOnce -and $cells[$tickCol] -ne '0') {
    $cells[$xCol] = ([double]$cells[$xCol] + 0.25).ToString('0.0000', [cultureinfo]::InvariantCulture)
    $movedOnce = $true
  }
  $clockMoved.Add(($cells -join "`t"))
}
if (-not $movedOnce -or -not (Test-EngineClock $clockMoved.ToArray() $warpRows).Error) {
  Write-Host 'FAIL  engine clock: a position moved 0.25 units inside a leg passed the clock check'
  exit 1
}

# A retail prefix is the frozen reference for these engine instants: a retail row and the replay's
# row at the same tick must name the same instant, or the comparison is between different times.
$retailInstants = 0
if ($RetailPath) {
  $retailHeader = @(Get-Content -LiteralPath $RetailPath | Where-Object { $_ -match '^\s*tick\b' } | Select-Object -First 1) -split "`t"
  $retailTsCol = [Array]::IndexOf($retailHeader, 't_s')
  if ($retailTsCol -lt 0) {
    Write-Host ("FAIL  engine clock: {0} has no t_s column" -f $man.Retail)
    exit 1
  }
  $replayTs = @{}
  foreach ($line in $traceLines | Select-Object -Skip 1) {
    $cells = @($line -split "`t")
    $replayTs[[int]$cells[$tickCol]] = $cells[$t_sCol]
  }
  foreach ($line in Get-Content -LiteralPath $RetailPath) {
    if ($line -match '^\s*(#|$)') { continue }
    $cells = @($line -split "`t")
    if ($cells[0] -eq 'tick') { continue }
    $tick = [int]$cells[0]
    if (-not $replayTs.ContainsKey($tick)) {
      Write-Host ("FAIL  engine clock: the retail prefix samples tick {0}, which the replay does not" -f $tick)
      exit 1
    }
    if ($replayTs[$tick] -ne $cells[$retailTsCol]) {
      Write-Host ("FAIL  engine clock: tick {0} is {1} s in the retail prefix and {2} s in the replay" -f $tick, $cells[$retailTsCol], $replayTs[$tick])
      exit 1
    }
    $retailInstants++
  }
}
Write-Host ("PASS  engine clock: {0} sample(s) at the engine's own instants, {1} leg boundary row(s) (the plan's warps), velocity x engine time on every other window, and the retail prefix's {2} row(s) sampled at the same instants; a 0.25-unit move inside a leg is rejected" -f $clock.Checked, $clock.Boundaries, $retailInstants)


# 2. The committed oracle. The comparator is the app's own `--route-compare`, reading both traces
# against the manifest; exit code is the gate. `--events-per-row` is the oracle's rule: the port
# fixture and the replay share the port's fixed grid, so a latched event that trips on an earlier row
# is a different route and fails here. A retail prefix below keeps the last-row-only grade, because
# its holds advance a variable amount of engine time.
& $Exe --route-compare $ManifestPath $PortPath $runA --events-per-row
if ($LASTEXITCODE -ne 0) {
  Write-Host 'FAIL  the replay does not match the committed route fixture (route-compare above)'
  exit 1
}
Write-Host ("PASS  oracle: the replay matches {0}" -f $man.Port)

# 3. The comparator must reject a trace with one field moved. `-Perturb` is the explicit proof; it is
# also what the roadmap's acceptance asks the gate to demonstrate.
$perturbed = Join-Path $OutDir "$Name-route-perturbed.tsv"
$lines = Get-Content -LiteralPath $runA
$header = @($lines[0] -split "`t")
$xColumn = [Array]::IndexOf($header, 'x')
if ($xColumn -lt 0) { throw 'the route trace has no x column' }
$rows = New-Object System.Collections.Generic.List[string]
$rows.Add($lines[0])
$moved = $false
foreach ($line in $lines | Select-Object -Skip 1) {
  $cells = @($line -split "`t")
  if (-not $moved -and $cells[$xColumn] -ne '-') {
    $cells[$xColumn] = ([double]$cells[$xColumn] + 0.25).ToString('0.0000', [cultureinfo]::InvariantCulture)
    $moved = $true
  }
  $rows.Add(($cells -join "`t"))
}
Set-Content -LiteralPath $perturbed -Value $rows -Encoding utf8

& $Exe --route-compare $ManifestPath $PortPath $perturbed --events-per-row 2>&1 | Out-Null
if ($LASTEXITCODE -eq 0) {
  Write-Host 'FAIL  self-check: a trace with x moved 0.25 units passed the comparator'
  exit 1
}
Write-Host 'PASS  self-check: a trace with x moved 0.25 units is rejected'
if ($Perturb) {
  Write-Host 'route gate: the perturbed trace failed and the unmodified trace passed, as required'
}

# 4. Retail parity, at the epsilon the fixture states. The fixture is the oracle, so the tolerance is
# part of it: `# epsilon <units>` is the harness's own resolution (see the file's header).
if (-not $RetailPath) {
  Write-Host ("SKIP  retail: {0} names no retail prefix; the port oracle above is port-side evidence, not parity" -f $Manifest)
} else {
  $stated = Select-String -LiteralPath $RetailPath -Pattern '^\s*#\s*epsilon\s+([0-9.]+)' | Select-Object -First 1
  if (-not $stated) {
    Write-Host ("FAIL  retail: {0} states no '# epsilon <units>' tolerance" -f $man.Retail)
    exit 1
  }
  $fixtureEpsilon = [double]$stated.Matches[0].Groups[1].Value
  $tolerance = if ($Epsilon -gt 0) { $Epsilon } else { $fixtureEpsilon }
  if ($Epsilon -gt 0 -and $Epsilon -ne $fixtureEpsilon) {
    Write-Host ("note: comparing at {0} (the fixture states {1})" -f $Epsilon, $fixtureEpsilon)
  }
  # The retail prefix stops where the port-only segment starts: the plan's first warp the manifest
  # names. That warp's row is the port-only pose, not the pose the fixture measured, so the fixture is
  # graded over the rows strictly before it; the rows after are the evidence checks' and the port
  # oracle's subject.
  $cutTick = $null
  $planTick = 0
  foreach ($line in Get-Content -LiteralPath $RoutePath) {
    if ($line -match '^\s*(#|$)') { continue }
    $cells = @($line -split "`t" | Where-Object { $_ -ne '' })
    switch ($cells[0]) {
      'input' { $planTick += [int]$cells[1] }
      'wait' { $planTick += [int]$cells[1] }
      'warp' { if ($null -eq $cutTick -and $cells[1] -eq $man.RetailWarp) { $cutTick = $planTick } }
    }
  }
  if ($null -eq $cutTick) {
    Write-Host ("FAIL  retail: the plan has no ``{0}`` warp, so its port-only segment has no start" -f $man.RetailWarp)
    exit 1
  }
  $retailSlice = Join-Path $OutDir "$Name-route-retail-slice.tsv"
  $sliceHeader = $false
  $sliceRows = New-Object System.Collections.Generic.List[string]
  foreach ($line in Get-Content -LiteralPath $RetailPath) {
    if ($line -match '^\s*(#|$)') { continue }
    if (-not $sliceHeader) {
      $sliceHeader = $true
      $sliceRows.Add($line)
      continue
    }
    if ([int](($line -split "`t")[0]) -lt $cutTick) { $sliceRows.Add($line) }
  }
  Set-Content -LiteralPath $retailSlice -Value $sliceRows -Encoding utf8

  $env:BK_ROUTE_EPSILON = $tolerance.ToString([cultureinfo]::InvariantCulture)
  try {
    & $Exe --route-compare $ManifestPath $retailSlice $runA
    $retailOk = $LASTEXITCODE -eq 0
  } finally {
    Remove-Item Env:BK_ROUTE_EPSILON -ErrorAction SilentlyContinue
  }
  # A drift report, not a verdict (user decision after spec #99): the frozen retail capture is confounded
  # by its clock quantisation and its AI window (#106), so a port change that follows the decomp may
  # move these rows without being wrong. Read the drift against the decomp; never tune it back.
  if (-not $retailOk) {
    Write-Host ("DRIFT retail: the replay differs from {0} beyond {1} (reported, not failed; see the mismatches above)" -f $man.Retail, $tolerance)
  } else {
    Write-Host ("PASS  retail: the replay matches {0} within {1} over the {2} row(s) before the {3} warp at tick {4}" -f $man.Retail, $tolerance, ($sliceRows.Count - 1), $man.RetailWarp, $cutTick)
  }
}

# 5. Mechanic provenance (issue #14 AC2). Every mechanic the route exercises names the engine
# function it was transliterated from, that function's decomp address and the port symbol. A
# mechanic still on re-derived code names its deviation-ledger entry, and the entry must really be
# in the ledger: a deviation cannot be hidden by leaving this file silent about it.
$ProvenancePath = Resolve-PathUnderRoot $man.Provenance
if (-not (Test-Path -LiteralPath $ProvenancePath)) {
  Write-Host "FAIL  provenance: missing $ProvenancePath"
  exit 1
}
$RoadmapPath = Resolve-PathUnderRoot 'docs/porting-roadmap.md'
$RequiredMechanics = $man.Mechanics
$seenMechanics = @{}
$provenanceRows = 0
foreach ($line in Get-Content -LiteralPath $ProvenancePath) {
  if ($line -match '^\s*(#|$)') { continue }
  $f = @($line -split "`t")
  while ($f.Count -lt 7) { $f += '' }
  $mechanic = $f[0].Trim(); $function = $f[1].Trim(); $address = $f[2].Trim()
  $symbol = $f[3].Trim(); $source = $f[4].Trim(); $status = $f[5].Trim(); $ledger = $f[6].Trim()
  if ($RequiredMechanics -notcontains $mechanic) {
    Write-Host ("FAIL  provenance: mechanic '{0}' is not one the route exercises" -f $mechanic)
    exit 1
  }
  $seenMechanics[$mechanic] = $true
  if (-not $function -or $address -notmatch '^0x[0-9a-fA-F]{6,8}$') {
    Write-Host ("FAIL  provenance: {0} names no engine function/address ('{1}' '{2}')" -f $mechanic, $function, $address)
    exit 1
  }
  if ($status -eq 'ported') {
    $sourcePath = Resolve-PathUnderRoot $source
    if (-not (Test-Path -LiteralPath $sourcePath)) {
      Write-Host ("FAIL  provenance: {0} names the source {1}, which does not exist" -f $mechanic, $source)
      exit 1
    }
    if (-not (Select-String -LiteralPath $sourcePath -Pattern $symbol -SimpleMatch -Quiet)) {
      Write-Host ("FAIL  provenance: {0} names `{1}` ({2}) but {3} has no '{4}'" -f $mechanic, $function, $address, $source, $symbol)
      exit 1
    }
  } elseif ($status -eq 'deviated') {
    if (-not $ledger) {
      Write-Host ("FAIL  provenance: {0} is deviated but names no ledger entry" -f $mechanic)
      exit 1
    }
    if (-not (Select-String -LiteralPath $RoadmapPath -Pattern $ledger -SimpleMatch -Quiet)) {
      Write-Host ("FAIL  provenance: {0} deviates to ledger entry '{1}', which docs/porting-roadmap.md does not carry" -f $mechanic, $ledger)
      exit 1
    }
  } else {
    Write-Host ("FAIL  provenance: {0} has unknown status '{1}' (ported or deviated)" -f $mechanic, $status)
    exit 1
  }
  $provenanceRows++
}
foreach ($mechanic in $RequiredMechanics) {
  if (-not $seenMechanics.ContainsKey($mechanic)) {
    Write-Host ("FAIL  provenance: the route exercises '{0}' but the provenance file does not name it" -f $mechanic)
    exit 1
  }
}
Write-Host ("PASS  provenance: {0} row(s) cover the route's {1} mechanics with the engine function and address" -f $provenanceRows, $RequiredMechanics.Count)

# 6. The prerequisite gates. A route replay runs with `--no-ai`, so combat and the audio route are
# measured by their own gates against their own frozen references; this gate's verdict includes the
# ones the manifest names.
if ($man.Prereqs.Count -eq 0) {
  Write-Host 'PASS  prerequisites: the manifest names none'
} elseif ($SkipPrereqs) {
  Write-Host ('SKIP  prerequisites: -SkipPrereqs (the verdict does not cover {0})' -f ($man.Prereqs -join ', '))
} else {
  $pwsh = (Get-Command pwsh -ErrorAction SilentlyContinue).Source
  if (-not $pwsh) { $pwsh = (Get-Process -Id $PID).Path }
  foreach ($gate in $man.Prereqs) {
    $gatePath = Join-Path $PSScriptRoot $gate
    $gateLog = Join-Path $OutDir (([System.IO.Path]::GetFileNameWithoutExtension($gate)) + '.log')
    Write-Host ("route gate: running the prerequisite {0}..." -f $gate)
    & $pwsh -NoProfile -File $gatePath *> $gateLog
    if ($LASTEXITCODE -ne 0) {
      $tail = @(Get-Content -LiteralPath $gateLog -ErrorAction SilentlyContinue | Select-Object -Last 12) -join "`n"
      Write-Host ("FAIL  prerequisite {0} failed (see {1}):" -f $gate, $gateLog)
      Write-Host $tail
      exit 1
    }
    $passLines = @(Get-Content -LiteralPath $gateLog | Where-Object { $_ -match '^PASS|0 failure' } | Select-Object -Last 3) -join '; '
    Write-Host ("PASS  prerequisite {0}: {1}" -f $gate, $passLines)
  }
}

Write-Host 'route gate: 0 failure(s)'
exit 0
