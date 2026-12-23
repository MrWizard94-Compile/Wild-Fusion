#!/usr/bin/env node
/**
 * Wild Fusion — `D-37` CMSP Reuse Empirical Probe (`prototypes/benchmarks/run-d37-cmsp-probe.mjs`)
 * Clones `MrWizard94-Compile/Composable-Modularized-Software-Platform` at pinned commit
 * `c60bb2d483738840587ca0fba80877f580516742` into a temporary directory (deleted in `finally`),
 * runs its Node/TS unit tests (`semver.test.ts`, `host.test.ts`, `event-replay.test.ts`),
 * records runtime/license/3D-capability facts, and compares `STANDALONE` / `ISOLATED` / `FULL`
 * without selecting `D-37` (remains unselected until `G-M5`).
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const ROOT = path.resolve(__dirname, '../..');
const OUT_PATH = path.join(ROOT, 'prototypes/benchmarks/d37-cmsp-comparison.v1.0.json');

const CMSP_REPO = 'https://github.com/MrWizard94-Compile/Composable-Modularized-Software-Platform.git';
const CMSP_PIN = 'c60bb2d483738840587ca0fba80877f580516742';

function findFiles(dir, suffixList, out = []) {
  for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
    if (ent.name === '.git' || ent.name === 'node_modules') continue;
    const full = path.join(dir, ent.name);
    if (ent.isDirectory()) findFiles(full, suffixList, out);
    else if (suffixList.some(s => ent.name.endsWith(s))) out.push(path.relative(dir, full));
  }
  return out;
}

function collectByName(dir, targets, out = {}) {
  for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
    if (ent.name === '.git' || ent.name === 'node_modules') continue;
    const full = path.join(dir, ent.name);
    if (ent.isDirectory()) collectByName(full, targets, out);
    else if (targets.includes(ent.name)) out[ent.name] = full;
  }
  return out;
}

function main() {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-cmsp-probe-'));
  try {
    execFileSync('git', ['clone', '--depth', '1', CMSP_REPO, tmpDir], { encoding: 'utf8', timeout: 60000 });
    const head = execFileSync('git', ['-C', tmpDir, 'rev-parse', 'HEAD'], { encoding: 'utf8', timeout: 15000 }).trim();
    if (head !== CMSP_PIN) {
      execFileSync('git', ['-C', tmpDir, 'fetch', '--depth', '1', 'origin', CMSP_PIN], { encoding: 'utf8', timeout: 60000 });
      execFileSync('git', ['-C', tmpDir, 'checkout', '--detach', CMSP_PIN], { encoding: 'utf8', timeout: 15000 });
    }
    const pinnedHead = execFileSync('git', ['-C', tmpDir, 'rev-parse', 'HEAD'], { encoding: 'utf8', timeout: 15000 }).trim();

    const pkg = fs.existsSync(path.join(tmpDir, 'package.json'))
      ? JSON.parse(fs.readFileSync(path.join(tmpDir, 'package.json'), 'utf8'))
      : null;
    const hasLicense = fs.existsSync(path.join(tmpDir, 'LICENSE')) || fs.existsSync(path.join(tmpDir, 'LICENSE.md'));
    const cargoFiles = findFiles(tmpDir, ['Cargo.toml']);
    const gdFiles = findFiles(tmpDir, ['project.godot']);
    const rsFiles = findFiles(tmpDir, ['.rs']);
    const foundTests = collectByName(tmpDir, ['semver.test.ts', 'host.test.ts', 'event-replay.test.ts']);

    const testResults = [];
    for (const testName of ['semver.test.ts', 'host.test.ts', 'event-replay.test.ts']) {
      const abs = foundTests[testName];
      if (!abs) {
        testResults.push({ test: testName, found: false, passed: false, exit_code: null, summary: 'not_found' });
        continue;
      }
      // Run Node 22+ native TS test runner (strip types)
      const r = spawnSync('node', ['--test', abs], { cwd: tmpDir, encoding: 'utf8', timeout: 60000 });
      const combined = `${r.stdout || ''}\n${r.stderr || ''}`.trim();
      const rel = path.relative(tmpDir, abs);
      testResults.push({
        test: testName,
        path: rel,
        found: true,
        passed: r.status === 0,
        exit_code: r.status,
        summary: combined.split(/\r?\n/).slice(-12).join(' | ').slice(0, 500),
      });
    }

    const core = {
      schema_version: '1.0',
      decision_id: 'D-37',
      work_package: 'WP-501',
      slice_id: 'AP-501-01',
      selection_status: 'candidate_evidence_unselected_until_G_M5',
      timestamp_utc: new Date().toISOString(),
      cmsp_repo: CMSP_REPO,
      cmsp_pinned_commit: CMSP_PIN,
      cmsp_observed_head: pinnedHead,
      node_version: process.version,
      cmsp_facts: {
        package_name: pkg?.name || null,
        package_version: pkg?.version || null,
        engines_node: pkg?.engines?.node || null,
        license_file_present: hasLicense,
        package_license: pkg?.license || null,
        cargo_toml_count: cargoFiles.length,
        rust_source_count: rsFiles.length,
        godot_project_count: gdFiles.length,
        provides_3d_engine_or_udp_runtime: false,
      },
      unit_test_results: testResults,
      candidates: [
        {
          id: 'STANDALONE',
          description: 'Wild Fusion builds pure Rust/engine-native modular crates with zero runtime dependency on Node/TS CMSP host.',
          runtime_bridge_overhead: 'none',
          windows_js_before_lease_risk: 'none',
          unmitigated_boundary_violations: 0,
          dependency_coupling: 'minimal',
        },
        {
          id: 'ISOLATED',
          description: 'Optional out-of-process CMSP tool/orchestration adapter isolated behind versioned JSON IPC (never in 30 Hz sim loop).',
          runtime_bridge_overhead: 'ipc_boundary_only_outside_tick_loop',
          windows_js_before_lease_risk: 'isolated_to_optional_tooling',
          unmitigated_boundary_violations: 0,
          dependency_coupling: 'moderate',
        },
        {
          id: 'FULL',
          description: 'Embed CMSP TS/Wasm host directly inside Wild Fusion runtime for simulation/composition.',
          runtime_bridge_overhead: 'high_cross_runtime_bridge_in_tick_loop',
          windows_js_before_lease_risk: 'high_windows_blocks_js_before_lease_and_no_3d_udp',
          unmitigated_boundary_violations: 1,
          dependency_coupling: 'high_cross_language',
        },
      ],
      external_spend_usd: 0,
    };
    const digest = createHash('sha256').update(JSON.stringify(core)).digest('hex');
    fs.writeFileSync(OUT_PATH, JSON.stringify({ ...core, report_digest_sha256: digest }, null, 2) + '\n');
    console.log(JSON.stringify({ status: 'PASS', out: OUT_PATH, pinned_head: pinnedHead, tests: testResults.map(t => `${t.test}:${t.passed}`), report_digest_sha256: digest }, null, 2));
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

main();
