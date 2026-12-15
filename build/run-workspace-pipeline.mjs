#!/usr/bin/env node
/**
 * Wild Fusion — Canonical Clean Environment Workspace Pipeline Adapter (`WP-101` / `AP-101-02`)
 * Canonical entrypoints: setup | format | lint | test | build | server-smoke | capture | all
 * Uses argv array invocation (no shell interpolation), strips DISPLAY/WAYLAND_DISPLAY/XDG_RUNTIME_DIR,
 * compiles solely inside an ephemeral /tmp CARGO_TARGET_DIR deleted in `finally`, and exits non-zero
 * on any missing tool, formatting violation, compiler/lint error, failing test, or build failure.
 */
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const ROOT = process.cwd();
const VALID_STEPS = ['setup', 'format', 'lint', 'test', 'build', 'server-smoke', 'capture', 'all'];

function parseArgs(argv) {
  const opts = {
    step: 'all',
    seed: '10102',
    ticks: '90',
    cargoBin: '/opt/cargo/bin/cargo',
    rustfmtBin: '/opt/cargo/bin/rustfmt',
    probeManifest: 'toolchain/probes/headless-server-probe/Cargo.toml',
    captureDir: null,
  };
  for (const arg of argv) {
    if (arg.startsWith('--step=')) opts.step = arg.slice('--step='.length);
    else if (arg.startsWith('--seed=')) opts.seed = arg.slice('--seed='.length);
    else if (arg.startsWith('--ticks=')) opts.ticks = arg.slice('--ticks='.length);
    else if (arg.startsWith('--cargo-bin=')) opts.cargoBin = arg.slice('--cargo-bin='.length);
    else if (arg.startsWith('--rustfmt-bin=')) opts.rustfmtBin = arg.slice('--rustfmt-bin='.length);
    else if (arg.startsWith('--probe-manifest=')) opts.probeManifest = arg.slice('--probe-manifest='.length);
    else if (arg.startsWith('--capture-dir=')) opts.captureDir = arg.slice('--capture-dir='.length);
  }
  return opts;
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

function runCmd(cmd, args, { cwd = ROOT, env = strippedEnv(), timeout = 60000 } = {}) {
  return spawnSync(cmd, args, { cwd, env, encoding: 'utf8', timeout });
}

function sha256Abs(abs) {
  return createHash('sha256').update(fs.readFileSync(abs)).digest('hex');
}

function firstLine(text) {
  return String(text || '')
    .split(/\r?\n/)
    .map(l => l.trim())
    .find(Boolean) || '';
}

function runPipeline(opts) {
  if (!VALID_STEPS.includes(opts.step)) {
    throw new Error(`invalid_pipeline_step:${opts.step}`);
  }

  const manifestAbs = path.isAbsolute(opts.probeManifest) ? opts.probeManifest : path.join(ROOT, opts.probeManifest);
  const crateDir = path.dirname(manifestAbs);
  const mainRsAbs = path.join(crateDir, 'src', 'main.rs');
  const lockAbs = path.join(crateDir, 'Cargo.lock');
  const useLocked = fs.existsSync(lockAbs);

  const tmpRoot = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-pipeline-'));
  const targetDir = path.join(tmpRoot, 'target');
  const homeDir = path.join(tmpRoot, 'home');
  fs.mkdirSync(targetDir, { recursive: true });
  fs.mkdirSync(homeDir, { recursive: true });

  const buildEnv = strippedEnv({
    HOME: homeDir,
    CARGO_HOME: path.join(homeDir, '.cargo'),
    CARGO_TARGET_DIR: targetDir,
    CARGO_NET_OFFLINE: 'true',
    CARGO_INCREMENTAL: '0',
    RUSTFLAGS: `-D warnings -C debuginfo=0 --remap-path-prefix=${ROOT}=/wf-src --remap-path-prefix=${crateDir}=/wf-crate --remap-path-prefix=${targetDir}=/wf-target --remap-path-prefix=/opt/cargo=/wf-cargo`,
  });

  const stepResults = {};
  let builtBinaryPath = null;
  let binarySha256 = null;
  let serverSmokeJson = null;

  const execSteps =
    opts.step === 'all'
      ? ['setup', 'format', 'lint', 'test', 'build', 'server-smoke', 'capture']
      : opts.step === 'server-smoke'
        ? ['build', 'server-smoke']
        : [opts.step];

  try {
    for (const s of execSteps) {
      if (s === 'setup') {
        if (!fs.existsSync(opts.cargoBin)) {
          throw new Error(`missing_required_tool:cargo:${opts.cargoBin}`);
        }
        if (!fs.existsSync(opts.rustfmtBin)) {
          throw new Error(`missing_required_tool:rustfmt:${opts.rustfmtBin}`);
        }
        if (!fs.existsSync(path.join(ROOT, 'toolchain/toolchain-manifest.v1.0.json'))) {
          throw new Error('missing_toolchain_manifest');
        }
        if (!fs.existsSync(path.join(ROOT, 'toolchain/workspace-conventions.v1.0.json'))) {
          throw new Error('missing_workspace_conventions');
        }
        if (fs.existsSync(path.join(ROOT, 'target')) || fs.existsSync(path.join(ROOT, 'toolchain/probes/headless-server-probe/target'))) {
          throw new Error('repo_target_dir_forbidden');
        }
        const ver = runCmd(opts.cargoBin, ['--version'], { env: buildEnv, timeout: 15000 });
        if (ver.status !== 0) {
          throw new Error(`cargo_version_probe_failed:exit=${ver.status}:${firstLine(ver.stderr)}`);
        }
        stepResults.setup = { status: 'PASS', cargo_version: firstLine(ver.stdout) };
      } else if (s === 'format') {
        if (!fs.existsSync(opts.rustfmtBin)) {
          throw new Error(`missing_required_tool:rustfmt:${opts.rustfmtBin}`);
        }
        const res = runCmd(opts.rustfmtBin, ['--check', mainRsAbs], { env: strippedEnv(), timeout: 15000 });
        if (res.status !== 0) {
          throw new Error(`format_check_failed:exit=${res.status}:${firstLine(res.stderr || res.stdout)}`);
        }
        stepResults.format = { status: 'PASS' };
      } else if (s === 'lint') {
        if (!fs.existsSync(opts.cargoBin)) {
          throw new Error(`missing_required_tool:cargo:${opts.cargoBin}`);
        }
        const args = ['check', '--offline'];
        if (useLocked) args.push('--locked');
        args.push('--manifest-path', manifestAbs);
        const res = runCmd(opts.cargoBin, args, { env: buildEnv, timeout: 60000 });
        if (res.status !== 0) {
          throw new Error(`lint_check_failed:exit=${res.status}:${firstLine(res.stderr || res.stdout)}`);
        }
        stepResults.lint = { status: 'PASS' };
      } else if (s === 'test') {
        if (!fs.existsSync(opts.cargoBin)) {
          throw new Error(`missing_required_tool:cargo:${opts.cargoBin}`);
        }
        const args = ['test', '--offline'];
        if (useLocked) args.push('--locked');
        args.push('--manifest-path', manifestAbs);
        const res = runCmd(opts.cargoBin, args, { env: buildEnv, timeout: 60000 });
        if (res.status !== 0) {
          throw new Error(`unit_tests_failed:exit=${res.status}:${firstLine(res.stdout || res.stderr)}`);
        }
        const match = (res.stdout || '').match(/test result: ok\. (\d+) passed; 0 failed;/);
        stepResults.test = { status: 'PASS', tests_passed: match ? Number(match[1]) : 0 };
      } else if (s === 'build') {
        if (!fs.existsSync(opts.cargoBin)) {
          throw new Error(`missing_required_tool:cargo:${opts.cargoBin}`);
        }
        const args = ['build', '--offline', '--release'];
        if (useLocked) args.push('--locked');
        args.push('--manifest-path', manifestAbs);
        const res = runCmd(opts.cargoBin, args, { env: buildEnv, timeout: 60000 });
        if (res.status !== 0) {
          throw new Error(`build_failed:exit=${res.status}:${firstLine(res.stderr || res.stdout)}`);
        }
        const cargoTomlText = fs.readFileSync(manifestAbs, 'utf8');
        const pkgNameMatch = cargoTomlText.match(/^name\s*=\s*"([^"]+)"/m);
        const binName = pkgNameMatch ? pkgNameMatch[1] : 'wf-headless-server-probe';
        builtBinaryPath = path.join(targetDir, 'release', binName);
        if (!fs.existsSync(builtBinaryPath)) {
          throw new Error(`built_binary_missing:${builtBinaryPath}`);
        }
        binarySha256 = sha256Abs(builtBinaryPath);
        stepResults.build = { status: 'PASS', binary_sha256: binarySha256 };
      } else if (s === 'server-smoke') {
        if (!builtBinaryPath) {
          throw new Error('server_smoke_requires_built_binary');
        }
        const smokeRes = runCmd(builtBinaryPath, [`--seed=${opts.seed}`, `--ticks=${opts.ticks}`], {
          env: strippedEnv({ HOME: homeDir }),
          timeout: 15000,
        });
        if (smokeRes.status !== 0) {
          throw new Error(`server_smoke_failed:exit=${smokeRes.status}:${firstLine(smokeRes.stderr || smokeRes.stdout)}`);
        }
        serverSmokeJson = JSON.parse(firstLine(smokeRes.stdout));
        if (
          serverSmokeJson.display_required !== false ||
          serverSmokeJson.gpu_required !== false ||
          serverSmokeJson.status !== 'ok'
        ) {
          throw new Error('server_smoke_contract_violation');
        }
        stepResults['server-smoke'] = { status: 'PASS', output: serverSmokeJson };
      } else if (s === 'capture') {
        const captureSummary = {
          schema_version: '1.0',
          step: opts.step,
          binary_sha256: binarySha256,
          server_smoke: serverSmokeJson,
          steps: stepResults,
          status: 'PASS',
        };
        if (opts.captureDir) {
          fs.mkdirSync(opts.captureDir, { recursive: true });
          fs.writeFileSync(path.join(opts.captureDir, 'pipeline-capture.json'), JSON.stringify(captureSummary, null, 2) + '\n');
        }
        stepResults.capture = { status: 'PASS', persisted: Boolean(opts.captureDir) };
      }
    }

    return {
      tool: 'run-workspace-pipeline.mjs',
      step: opts.step,
      status: 'PASS',
      binary_sha256: binarySha256,
      server_smoke: serverSmokeJson,
      steps: stepResults,
    };
  } finally {
    fs.rmSync(tmpRoot, { recursive: true, force: true });
  }
}

function main() {
  const opts = parseArgs(process.argv.slice(2));
  try {
    const out = runPipeline(opts);
    console.log(JSON.stringify(out, null, 2));
  } catch (err) {
    console.error(JSON.stringify({
      tool: 'run-workspace-pipeline.mjs',
      step: opts.step,
      status: 'FAIL',
      error: err.message,
    }, null, 2));
    process.exitCode = 1;
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
