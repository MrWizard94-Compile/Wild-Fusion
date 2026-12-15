#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M1 (WP-104/OUT-01) Common Seed Runner & Log/Metric Capture
 * Executes `wf-headless-server-probe` deterministically inside an isolated /tmp target dir
 * stripped of display/GPU env vars, captures raw logs, host/env fingerprint, SHA-256 digests,
 * and emits an immutable schema-validated evidence envelope (`schema_valid_fixture_only`).
 */
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const ROOT = process.cwd();
const PROBE_MANIFEST = 'toolchain/probes/headless-server-probe/Cargo.toml';
const TOOLCHAIN_MANIFEST = 'toolchain/toolchain-manifest.v1.0.json';
const WP101_ACC = 'build/wp-101-completion-acceptance.v1.0.json';

function parseArgs(argv) {
  const opts = {
    seed: 10401,
    ticks: 120,
    scenarioId: 'PLAN-CASE-03-ENVELOPE-FIXTURE',
    outDir: null,
  };
  for (const a of argv) {
    if (a.startsWith('--seed=')) opts.seed = Number(a.slice('--seed='.length));
    else if (a.startsWith('--ticks=')) opts.ticks = Number(a.slice('--ticks='.length));
    else if (a.startsWith('--scenario=')) opts.scenarioId = a.slice('--scenario='.length);
    else if (a.startsWith('--out-dir=')) opts.outDir = a.slice('--out-dir='.length);
  }
  return opts;
}

function sha256Text(text) {
  return createHash('sha256').update(text, 'utf8').digest('hex');
}

function sha256FileAbs(abs) {
  return createHash('sha256').update(fs.readFileSync(abs)).digest('hex');
}

function strippedEnv(extra = {}) {
  const env = {
    PATH: '/opt/nvm/current/bin:/opt/pyenv/shims:/opt/pyenv/bin:/opt/cargo/bin:/usr/local/bin:/usr/bin:/bin',
    RUSTUP_HOME: '/opt/rustup',
    CARGO_HOME: '/opt/cargo',
    PYENV_ROOT: '/opt/pyenv',
    NVM_DIR: '/opt/nvm',
    LC_ALL: 'C',
    LANG: 'C',
    ...extra,
  };
  delete env.DISPLAY;
  delete env.WAYLAND_DISPLAY;
  delete env.XDG_RUNTIME_DIR;
  return env;
}

export function runScenario({
  seed = 10401,
  ticks = 120,
  scenarioId = 'PLAN-CASE-03-ENVELOPE-FIXTURE',
  timeoutMs = 60000,
  outDir = null,
} = {}) {
  if (!Number.isInteger(seed) || seed < 0) {
    throw new Error(`invalid_seed:${seed}`);
  }
  if (!Number.isInteger(ticks) || ticks <= 0) {
    throw new Error(`invalid_ticks:${ticks}`);
  }

  const tmpRoot = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-harness-'));
  const targetDir = path.join(tmpRoot, 'target');
  const homeDir = path.join(tmpRoot, 'home');
  fs.mkdirSync(targetDir, { recursive: true });
  fs.mkdirSync(homeDir, { recursive: true });

  const t0 = Date.now();
  try {
    const cargoBin = '/opt/cargo/bin/cargo';
    const crateDir = path.join(ROOT, 'toolchain/probes/headless-server-probe');
    const buildEnv = strippedEnv({
      HOME: homeDir,
      CARGO_HOME: path.join(homeDir, '.cargo'),
      CARGO_TARGET_DIR: targetDir,
      CARGO_NET_OFFLINE: 'true',
      CARGO_INCREMENTAL: '0',
      RUSTFLAGS: `-C debuginfo=0 --remap-path-prefix=${ROOT}=/wf-src --remap-path-prefix=${crateDir}=/wf-crate --remap-path-prefix=${targetDir}=/wf-target --remap-path-prefix=/opt/cargo=/wf-cargo`,
    });

    const buildRes = spawnSync(
      cargoBin,
      ['build', '--offline', '--locked', '--release', '--manifest-path', path.join(ROOT, PROBE_MANIFEST)],
      { cwd: ROOT, env: buildEnv, encoding: 'utf8', timeout: timeoutMs },
    );
    if (buildRes.status !== 0) {
      throw new Error(`harness_probe_build_failed:exit=${buildRes.status}:${buildRes.stderr}`);
    }

    const binPath = path.join(targetDir, 'release', 'wf-headless-server-probe');
    if (!fs.existsSync(binPath)) {
      throw new Error('harness_probe_binary_missing');
    }
    const binarySha256 = sha256FileAbs(binPath);

    const execArgs = [`--seed=${seed}`, `--ticks=${ticks}`];
    const execRes = spawnSync(binPath, execArgs, {
      cwd: ROOT,
      env: strippedEnv({ HOME: homeDir }),
      encoding: 'utf8',
      timeout: timeoutMs,
    });
    const stdoutRaw = String(execRes.stdout || '').trim();
    const stderrRaw = String(execRes.stderr || '').trim();
    if (execRes.status !== 0 || !stdoutRaw) {
      throw new Error(`harness_probe_exec_failed:exit=${execRes.status}:stderr=${stderrRaw}`);
    }

    const metrics = JSON.parse(stdoutRaw.split(/\r?\n/)[0]);
    if (metrics.display_required !== false || metrics.gpu_required !== false || metrics.status !== 'ok') {
      throw new Error('harness_probe_runtime_contract_violation');
    }

    const inputFiles = [
      PROBE_MANIFEST,
      'toolchain/probes/headless-server-probe/Cargo.lock',
      'toolchain/probes/headless-server-probe/src/main.rs',
      TOOLCHAIN_MANIFEST,
      WP101_ACC,
    ];
    const inputHashes = {};
    for (const rel of inputFiles) {
      inputHashes[rel] = sha256FileAbs(path.join(ROOT, rel));
    }

    const logBlob = `${stdoutRaw}\n---stderr---\n${stderrRaw}\n`;
    const logSha256 = sha256Text(logBlob);

    const envelopeCore = {
      schema_version: '1.0',
      producer_wp: 'WP-104',
      output_id: 'WP-104/OUT-01',
      scenario_id: scenarioId,
      evidence_level: 'schema_valid_fixture_only',
      runtime_promotion_allowed: false,
      seed,
      ticks,
      command: ['wf-headless-server-probe', ...execArgs],
      exit_code: execRes.status,
      host_env_fingerprint: {
        os: 'Linux',
        arch: process.arch,
        node_version: process.version,
        display_stripped: true,
        gpu_required: false,
        pa03_workstation_probe_present: fs.existsSync(path.join(ROOT, 'planning/evidence/plan-case-05/workstation-probe-receipt.json')),
      },
      input_hashes: inputHashes,
      binary_sha256: binarySha256,
      log_sha256: logSha256,
      stdout_raw: stdoutRaw,
      stderr_raw: stderrRaw,
      metrics: {
        ...metrics,
        log_lines: stdoutRaw.split(/\r?\n/).length,
        stdout_bytes: Buffer.byteLength(stdoutRaw, 'utf8'),
        stderr_bytes: Buffer.byteLength(stderrRaw, 'utf8'),
      },
    };
    const envelopeSha256 = sha256Text(JSON.stringify(envelopeCore));
    const envelope = {
      ...envelopeCore,
      envelope_sha256: envelopeSha256,
    };

    if (outDir) {
      fs.mkdirSync(outDir, { recursive: true });
      fs.writeFileSync(path.join(outDir, 'envelope.json'), JSON.stringify(envelope, null, 2) + '\n');
      fs.writeFileSync(path.join(outDir, 'probe.log'), logBlob);
    }

    return {
      envelope,
      diagnostics: {
        elapsed_ms: Date.now() - t0,
        persisted_out_dir: Boolean(outDir),
      },
    };
  } finally {
    fs.rmSync(tmpRoot, { recursive: true, force: true });
  }
}

function main() {
  const opts = parseArgs(process.argv.slice(2));
  try {
    const res = runScenario(opts);
    console.log(JSON.stringify(res.envelope, null, 2));
  } catch (err) {
    console.error(JSON.stringify({
      tool: 'scenario-runner.mjs',
      status: 'FAIL',
      error: err.message,
    }, null, 2));
    process.exitCode = 1;
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
