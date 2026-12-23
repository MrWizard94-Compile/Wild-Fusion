param(
    [Parameter(Mandatory)][ValidateSet('Matrix','Soak')][string]$Mode,
    [Parameter(Mandatory)][string]$Binary,
    [Parameter(Mandatory)][string]$OutputRoot
)
$ErrorActionPreference='Stop'
if (-not $IsWindows) { throw 'Windows reference host required' }
if (-not [IO.Path]::IsPathFullyQualified($Binary) -or -not [IO.Path]::IsPathFullyQualified($OutputRoot)) { throw 'Absolute paths required' }
$binaryPath=(Resolve-Path -LiteralPath $Binary).Path
if ((Split-Path -Leaf $binaryPath) -ne 'wf-perf-bench.exe') { throw 'Unexpected benchmark binary' }
$root=[IO.Path]::GetFullPath($OutputRoot)
if (Test-Path -LiteralPath $root) { throw 'Output directory must not exist; preserve prior trials' }
New-Item -ItemType Directory -Path $root | Out-Null
$report=Join-Path $root 'report.json'
$work=Join-Path $root 'disposable-work'
$done=Join-Path $root 'done.txt'
$argv=if($Mode -eq 'Matrix') { @('matrix',$report,$work,'300') } else { @('soak-3x600s',$report,$done,$work) }
$psi=[Diagnostics.ProcessStartInfo]::new()
$psi.FileName=$binaryPath
$psi.UseShellExecute=$false
$psi.CreateNoWindow=$true
$psi.RedirectStandardOutput=$true
$psi.RedirectStandardError=$true
foreach($arg in $argv) { $psi.ArgumentList.Add($arg) }
$hostOS=Get-CimInstance Win32_OperatingSystem
$hostCPU=Get-CimInstance Win32_Processor | Select-Object -First 1
$volumeLetter=[IO.Path]::GetPathRoot($root).TrimEnd('\')
$volume=Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='$volumeLetter'"
$clock=[Diagnostics.Stopwatch]::StartNew()
$started=[DateTime]::UtcNow
$process=[Diagnostics.Process]::Start($psi)
$stdout=$process.StandardOutput.ReadToEndAsync()
$stderr=$process.StandardError.ReadToEndAsync()
$samples=[Collections.Generic.List[object]]::new()
$lastIo=-60
$interval=if($Mode -eq 'Matrix'){200}else{2000}
$timeout=if($Mode -eq 'Matrix'){300}else{2400}
$timeoutExceeded=$false
try {
    while(-not $process.HasExited) {
        $elapsed=$clock.Elapsed.TotalSeconds
        if($elapsed -gt $timeout) { $timeoutExceeded=$true; $process.Kill(); break }
        $process.Refresh()
        $transfer=$null
        if($elapsed-$lastIo -ge 30) {
            try {
                $cim=Get-CimInstance Win32_Process -Filter "ProcessId=$($process.Id)"
                if($null -ne $cim -and $null -ne $cim.WriteTransferCount) { $transfer=[uint64]$cim.WriteTransferCount }
            } catch { $transfer=$null }
            $lastIo=$elapsed
        }
        if($process.HasExited){break}
        $samples.Add([ordered]@{
            elapsed_s=[Math]::Round($elapsed,3)
            working_set_bytes=[int64]$process.WorkingSet64
            peak_working_set_bytes=[int64]$process.PeakWorkingSet64
            private_bytes=[int64]$process.PrivateMemorySize64
            cpu_seconds=[Math]::Round($process.TotalProcessorTime.TotalSeconds,4)
            cumulative_process_write_transfer_bytes=$transfer
        })
        Start-Sleep -Milliseconds $interval
    }
    $process.WaitForExit()
    $stdout.Result | Set-Content -Encoding utf8NoBOM (Join-Path $root 'stdout.log')
    $stderr.Result | Set-Content -Encoding utf8NoBOM (Join-Path $root 'stderr.log')
    $receipt=[ordered]@{
        schema_version='1.0'
        measurement_class='same_original_POT06_CLI_on_windows_with_external_process_telemetry'
        mode=$Mode
        baseline_sha='15baba7d014937fa9feb4f853ddc64fbd8a64b07'
        binary_sha256=(Get-FileHash -LiteralPath $binaryPath -Algorithm SHA256).Hash.ToLowerInvariant()
        started_at_utc=$started.ToString('o')
        ended_at_utc=[DateTime]::UtcNow.ToString('o')
        elapsed_seconds=[Math]::Round($clock.Elapsed.TotalSeconds,3)
        exit_code=$process.ExitCode
        timeout=$timeoutExceeded
        host=[ordered]@{
            os=$hostOS.Caption
            os_version=$hostOS.Version
            cpu=$hostCPU.Name
            logical_cores=$hostCPU.NumberOfLogicalProcessors
            physical_memory_bytes=[int64]$hostOS.TotalVisibleMemorySize*1024
            volume_fs=$volume.FileSystem
            volume_free_bytes=$volume.FreeSpace
        }
        report_sha256=if(Test-Path -LiteralPath $report){(Get-FileHash -LiteralPath $report -Algorithm SHA256).Hash.ToLowerInvariant()}else{$null}
        telemetry_scope='External process samples; process write-transfer count is OS-accounted bytes, not physical disk bytes; no whole-system or GPU claim. Historical internal Linux /proc values on Windows are not measured.'
        sampling_interval_ms=$interval
        samples=$samples
    }
    $receipt | ConvertTo-Json -Depth 8 | Set-Content -Encoding utf8NoBOM (Join-Path $root 'external-telemetry.json')
    if($timeoutExceeded -or $process.ExitCode -ne 0 -or -not (Test-Path -LiteralPath $report) -or $samples.Count -eq 0) { throw "Reference benchmark failed; retained output $root" }
    $parsed=Get-Content -LiteralPath $report -Raw | ConvertFrom-Json
    if($Mode -eq 'Matrix' -and ($parsed.cells.Count -ne 15 -or -not $parsed.all_cells_within_budget)){throw 'Reference matrix did not satisfy existing scope or budget'}
    if($Mode -eq 'Soak' -and ($parsed.runs.Count -ne 3 -or -not $parsed.all_runs_passed -or $parsed.warmup_elapsed_s -lt 59.94)){throw 'Reference soak did not satisfy existing scope or budget'}
    Write-Output "COMPLETED $Mode; $($samples.Count) process samples; report SHA $($receipt.report_sha256)"
} finally {
    $process.Dispose()
}
