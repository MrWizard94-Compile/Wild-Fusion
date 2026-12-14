#!/usr/bin/env node
/**
 * Wild Fusion — Cross-Platform Director Workstation Capability Probe Runner
 * Covers physical discrete GPU / native Windows OS probes referenced by PA-03
 * when executed interactively on the Director's workstation (e.g. C:\WPAI\Software\Wild_fusion).
 * Does NOT execute synthetic hardware spoofing on headless VMs.
 */
import { createHash } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const ROOT = process.cwd();
const OUT_FILE = path.join(ROOT, 'planning', 'evidence', 'plan-case-05', 'workstation-probe-receipt.json');

function runCmd(cmd, args) {
  const r = spawnSync(cmd, args, { encoding: 'utf8', timeout: 15000 });
  return { ok: r.status === 0, stdout: (r.stdout || '').trim(), stderr: (r.stderr || '').trim() };
}

function detectGpu() {
  if (process.platform === 'win32') {
    const ps = runCmd('powershell.exe', [
      '-NoProfile', '-Command',
      'Get-CimInstance Win32_VideoController | Select-Object Name,AdapterRAM,DriverVersion | ConvertTo-Json',
    ]);
    return { platform: 'win32', probe: 'Win32_VideoController', raw: ps };
  }
  const dri = fs.existsSync('/dev/dri') ? fs.readdirSync('/dev/dri') : [];
  const glx = runCmd('glxinfo', ['-B']);
  return { platform: process.platform, dev_dri: dri, glxinfo_B: glx };
}

function detectToolchain() {
  const tools = ['git', 'node', 'python3', 'rustc', 'cargo', 'blender', 'ffmpeg', 'sox'];
  const versions = {};
  for (const t of tools) {
    const r = runCmd(t, ['--version']);
    versions[t] = r.ok ? r.stdout.split(/\r?\n/)[0] : 'not_found';
  }
  return versions;
}

function main() {
  const gpu = detectGpu();
  const toolchain = detectToolchain();
  const hasDiscreteGpu = process.platform === 'win32'
    ? /NVIDIA|Radeon|AMD|Arc/i.test(gpu.raw?.stdout || '')
    : (Array.isArray(gpu.dev_dri) && gpu.dev_dri.some(x => x.startsWith('renderD'))) && !/llvmpipe/i.test(gpu.glxinfo_B?.stdout || '');

  const receipt = {
    schema_version: '1.0',
    tool: 'planning/tools/run-workstation-probes.mjs',
    timestamp_utc: new Date().toISOString(),
    host: {
      hostname: os.hostname(),
      platform: process.platform,
      arch: process.arch,
      cpus: os.cpus().length,
      ram_gib: Number((os.totalmem() / (1024 ** 3)).toFixed(2)),
    },
    toolchain,
    gpu_probe: gpu,
    physical_discrete_gpu_detected: hasDiscreteGpu,
    native_windows_os_detected: process.platform === 'win32',
    pa03_gate_dispositions: {
      CAP_04_hardware_gpu: hasDiscreteGpu ? 'workstation_gpu_detected_ready_for_M5_timing' : 'phase_bounded_no_physical_gpu_blocks_WP102_WP103_M5',
      CAP_12_gpu_soak: hasDiscreteGpu ? 'workstation_gpu_detected_ready_for_benchmark' : 'phase_bounded_cpu_only_blocks_M5_M10',
      CAP_15_windows_install: process.platform === 'win32' ? 'windows_os_verified' : 'phase_bounded_linux_server_only_blocks_M10_M11_windows_client',
    },
    freeze_authorized: false,
  };
  receipt.receipt_sha256 = createHash('sha256').update(JSON.stringify(receipt)).digest('hex');

  if (process.argv.includes('--write')) {
    fs.mkdirSync(path.dirname(OUT_FILE), { recursive: true });
    fs.writeFileSync(OUT_FILE, JSON.stringify(receipt, null, 2) + '\n');
  }
  console.log(JSON.stringify(receipt, null, 2));
}

main();
