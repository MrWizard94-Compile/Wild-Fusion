#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M5 (WP-502 Slice 2 / AP-502-02)
 * Verifies IF-01..IF-10 locked interface registry (acyclic DAG + existing crate/receipt paths),
 * M6 disjoint path ownership map (matching planning/work-packages.v0.1.json),
 * offline pure-Rust wf-architecture-contracts (IF-08 read-only projection + D-17 HYBRID placement),
 * zero FORBIDDEN_RE engine/network dependencies, 11 unselected M5+ decisions, and 8 negative controls.
 *
 * Strictly read-only unless --write is explicitly passed.
 */
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { validateSliceReceipt } from '../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const AP502_01_SHA = '3f1c94cc91e3c5ea63b6780374cb4587704eaa5e';
const AP502_01_RECEIPT = 'architecture/ap-502-01-adr-receipt.v1.0.json';
const IF_REG_REL = 'architecture/interface-registry.v1.0.json';
const M6_MAP_REL = 'architecture/m6-path-ownership-map.v1.0.json';
const CRATE_DIR_REL = 'architecture/wf-architecture-contracts';
const CRATE_TOML_REL = `${CRATE_DIR_REL}/Cargo.toml`;
const CRATE_LOCK_REL = `${CRATE_DIR_REL}/Cargo.lock`;
const VERIFIER_REL = 'architecture/verify-ap-502-02-interfaces.mjs';
const OUT_REL = 'architecture/ap-502-02-interfaces-receipt.v1.0.json';
const DECISIONS_PATH = 'planning/adopted-decision-contracts.v1.0.json';
const WORK_PACKAGES_PATH = 'planning/work-packages.v0.1.json';

const FORBIDDEN_RE = /\b(bevy|wgpu|winit|godot|lightyear|tokio|reqwest|hyper|std::net|DefaultHasher)\b/;
const EXPECTED_INTERFACES = ['IF-01', 'IF-02', 'IF-03', 'IF-04', 'IF-05', 'IF-06', 'IF-07', 'IF-08', 'IF-09', 'IF-10'];
const M5_PLUS_UNSELECTED = ['D-01', 'D-17', 'D-33', 'D-37', 'D-41', 'D-15', 'D-25', 'D-20', 'D-21', 'D-32', 'D-39'];

function sha256File(rel) {
  return createHash('sha256').update(fs.readFileSync(path.join(ROOT, rel))).digest('hex');
}

function readJson(rel) {
  return JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
}

function readJsonIf(rel) {
  const abs = path.join(ROOT, rel);
  return fs.existsSync(abs) ? JSON.parse(fs.readFileSync(abs, 'utf8')) : null;
}

function gitArgv(args) {
  const r = spawnSync('git', args, { cwd: ROOT, encoding: 'utf8', timeout: 15000 });
  if (r.status !== 0) throw new Error(`git_failed:${args.join(' ')}:${r.stderr}`);
  return r.stdout.trim();
}

function scanRepoHygiene() {
  const symlinks = [];
  const targetDirs = [];
  const walk = (dir) => {
    for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
      if (ent.name === '.git' || ent.name === 'node_modules') continue;
      const abs = path.join(dir, ent.name);
      const rel = path.relative(ROOT, abs);
      if (ent.isSymbolicLink()) symlinks.push(rel);
      else if (ent.isDirectory()) {
        if (ent.name === 'target') targetDirs.push(rel);
        else walk(abs);
      }
    }
  };
  walk(ROOT);
  return { symlinks, targetDirs };
}

function assertAcyclic(nodes, getId, getDeps, tag) {
  const map = new Map(nodes.map(n => [getId(n), n]));
  const state = new Map(); // 0=unvisited, 1=visiting, 2=visited
  const visit = (id) => {
    const st = state.get(id) || 0;
    if (st === 1) throw new Error(`cycle_detected:${tag}:${id}`);
    if (st === 2) return;
    state.set(id, 1);
    const node = map.get(id);
    if (node) {
      for (const dep of getDeps(node)) {
        if (map.has(dep)) visit(dep);
      }
    }
    state.set(id, 2);
  };
  for (const id of map.keys()) visit(id);
}

function scanCrateSourcesForForbidden(crateRel) {
  const matches = [];
  const srcAbs = path.join(ROOT, crateRel, 'src');
  for (const ent of fs.readdirSync(srcAbs, { withFileTypes: true })) {
    if (!ent.isFile() || !ent.name.endsWith('.rs')) continue;
    const text = fs.readFileSync(path.join(srcAbs, ent.name), 'utf8');
    const m = text.match(FORBIDDEN_RE);
    if (m) matches.push(`${ent.name}:${m[0]}`);
  }
  return matches;
}

function assertAp50202(ctx) {
  const { ap50201Summary, ifReg, m6Map, wpDoc, decDoc, crateCheck, if08Probe, d17Probe, env } = ctx;
  if (!ap50201Summary || ap50201Summary.status !== 'independently_reviewed') {
    throw new Error('ap502_01_not_independently_reviewed');
  }
  if (env.branch !== 'main' || !env.ancestry_ok) {
    throw new Error('git_ancestry_or_branch_invalid');
  }
  if (env.symlink_count !== 0 || env.target_dir_count !== 0) {
    throw new Error(`repo_hygiene_violation:symlinks=${env.symlink_count}:targets=${env.target_dir_count}`);
  }

  // Verify upstream gate files exist
  for (const [gate, rel] of Object.entries(ifReg.upstream_accepted_gates || {})) {
    if (!fs.existsSync(path.join(ROOT, rel))) {
      throw new Error(`missing_upstream_gate_file:${gate}:${rel}`);
    }
  }

  // Verify IF-01..IF-10 complete, existing paths, and acyclic
  const ifIds = (ifReg.interfaces || []).map(x => x.id);
  for (const reqId of EXPECTED_INTERFACES) {
    if (!ifIds.includes(reqId)) throw new Error(`missing_interface_contract:${reqId}`);
  }
  for (const iface of ifReg.interfaces) {
    for (const key of ['actual_crate_or_module', 'acceptance_receipt', 'actual_schema_doc', 'hardened_module', 'actual_source_file', 'd17_placement_source_file']) {
      if (iface[key] && !fs.existsSync(path.join(ROOT, iface[key]))) {
        throw new Error(`missing_interface_path:${iface.id}:${iface[key]}`);
      }
    }
  }
  assertAcyclic(ifReg.interfaces, x => x.id, x => x.depends_on_interfaces || [], 'interfaces');

  // Verify M6 path ownership map matches planning/work-packages.v0.1.json, disjoint write sets, acyclic
  const plannedM6 = (wpDoc.packages || []).filter(w => w.milestone === 'M6');
  const plannedById = new Map(plannedM6.map(w => [w.id, w]));
  if ((m6Map.m6_work_packages || []).length !== plannedM6.length) {
    throw new Error(`m6_wp_count_mismatch:got=${(m6Map.m6_work_packages || []).length}:want=${plannedM6.length}`);
  }
  const writePrefixes = [];
  for (const wp of m6Map.m6_work_packages) {
    const planned = plannedById.get(wp.id);
    if (!planned) throw new Error(`unknown_m6_wp:${wp.id}`);
    if (JSON.stringify(wp.write_set) !== JSON.stringify(planned.write_set)) {
      throw new Error(`m6_write_set_drift:${wp.id}`);
    }
    for (const p of wp.write_set || []) {
      for (const existing of writePrefixes) {
        if (p === existing.prefix || p.startsWith(existing.prefix) || existing.prefix.startsWith(p)) {
          throw new Error(`overlapping_m6_write_set:${wp.id}:${p}:${existing.wp}`);
        }
      }
      writePrefixes.push({ wp: wp.id, prefix: p });
    }
  }
  assertAcyclic(m6Map.m6_work_packages, x => x.id, x => x.depends_on || [], 'm6_wps');

  // Verify pure-Rust offline crate checks
  if (!crateCheck.lock_exists || !crateCheck.tests_passed) {
    throw new Error('contracts_crate_tests_or_lock_failed');
  }
  if ((crateCheck.forbidden_source_matches || []).length > 0 || (crateCheck.forbidden_tree_matches || []).length > 0) {
    throw new Error(`forbidden_dependency_detected:${[...crateCheck.forbidden_source_matches, ...crateCheck.forbidden_tree_matches].join(',')}`);
  }

  // Verify live IF-08 and D-17 probes
  if (
    !if08Probe?.all_passed ||
    if08Probe.local_commit_rejected_code !== 'CLIENT_PREDICTION_CANNOT_COMMIT' ||
    if08Probe.bad_schema_rejected_code !== 'SCHEMA_VERSION_INCOMPATIBLE' ||
    if08Probe.tampered_digest_rejected_code !== 'PROJECTION_DIGEST_MISMATCH' ||
    if08Probe.stale_revision_rejected_code !== 'STALE_REVISION_DISCARDED' ||
    if08Probe.predicted_rollback_reason !== 'POWER_CUT_OVERLOAD'
  ) {
    throw new Error('if08_probe_invariant_failed');
  }
  if (
    !d17Probe?.all_passed ||
    d17Probe.selected_mode !== 'HYBRID' ||
    d17Probe.overlap_rejected_code !== 'CONCURRENT_OVERLAP_REJECTED' ||
    d17Probe.p2_balance_unchanged_after_overlap !== true ||
    d17Probe.bit_exact_reload !== true ||
    d17Probe.atomic_blueprint_rollback_verified !== true
  ) {
    throw new Error('d17_probe_invariant_failed');
  }

  // Verify 11 M5+ decisions remain unselected in planning/
  const decById = new Map((decDoc.decisions || []).map(d => [d.id, d]));
  for (const id of M5_PLUS_UNSELECTED) {
    const d = decById.get(id);
    if (!d || d.value_accepted !== false || (d.selection && d.selection.value !== null)) {
      throw new Error(`premature_decision_lock:${id}`);
    }
  }
}

function runNegativeControls(baseCtx) {
  const clone = (o) => JSON.parse(JSON.stringify(o));
  const tests = [
    {
      id: 'ap502_01_unreviewed_rejected',
      mutate: (c) => { c.ap50201Summary.status = 'self_tested_candidate'; },
      expectPrefix: 'ap502_01_not_independently_reviewed',
    },
    {
      id: 'missing_if08_interface_rejected',
      mutate: (c) => { c.ifReg.interfaces = c.ifReg.interfaces.filter(x => x.id !== 'IF-08'); },
      expectPrefix: 'missing_interface_contract:IF-08',
    },
    {
      id: 'cyclic_interface_dag_rejected',
      mutate: (c) => {
        const if01 = c.ifReg.interfaces.find(x => x.id === 'IF-01');
        if01.depends_on_interfaces.push('IF-08');
      },
      expectPrefix: 'cycle_detected:interfaces:',
    },
    {
      id: 'overlapping_m6_write_set_rejected',
      mutate: (c) => {
        const wp2 = c.m6Map.m6_work_packages.find(x => x.id === 'WP-F-002');
        const pl2 = c.wpDoc.packages.find(x => x.id === 'WP-F-002');
        wp2.write_set = ['production/features/F-001/'];
        pl2.write_set = ['production/features/F-001/'];
      },
      expectPrefix: 'overlapping_m6_write_set:WP-F-002',
    },
    {
      id: 'forbidden_engine_dep_in_contracts_rejected',
      mutate: (c) => { c.crateCheck.forbidden_tree_matches.push('bevy'); },
      expectPrefix: 'forbidden_dependency_detected:bevy',
    },
    {
      id: 'if08_client_commit_promoted_rejected',
      mutate: (c) => { c.if08Probe.local_commit_rejected_code = 'ALLOWED'; },
      expectPrefix: 'if08_probe_invariant_failed',
    },
    {
      id: 'd17_overlap_double_debit_rejected',
      mutate: (c) => { c.d17Probe.p2_balance_unchanged_after_overlap = false; },
      expectPrefix: 'd17_probe_invariant_failed',
    },
    {
      id: 'premature_d01_lock_in_planning_rejected',
      mutate: (c) => {
        const d01 = c.decDoc.decisions.find(d => d.id === 'D-01');
        d01.value_accepted = true;
      },
      expectPrefix: 'premature_decision_lock:D-01',
    },
  ];

  const cases = [];
  for (const t of tests) {
    const c = clone(baseCtx);
    t.mutate(c);
    let caught = null;
    try {
      assertAp50202(c);
    } catch (err) {
      caught = err.message;
    }
    if (!caught || !caught.startsWith(t.expectPrefix)) {
      throw new Error(`negative_control_failed:${t.id}:got=${caught}:wantPrefix=${t.expectPrefix}`);
    }
    cases.push({ id: t.id, detected: true, reason: caught });
  }
  return { total: cases.length, detected: cases.length, cases };
}

function runCrateVerification() {
  const tmpTarget = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-ap502-02-target-'));
  try {
    const env = {
      ...process.env,
      CARGO_NET_OFFLINE: 'true',
      CARGO_TARGET_DIR: tmpTarget,
      RUSTFLAGS: '-D warnings',
    };
    const lockExists = fs.existsSync(path.join(ROOT, CRATE_LOCK_REL));
    const treeRes = spawnSync('cargo', ['tree', '--offline', '--locked', '--manifest-path', CRATE_TOML_REL], {
      cwd: ROOT, env, encoding: 'utf8', timeout: 60000,
    });
    if (treeRes.status !== 0) throw new Error(`cargo_tree_failed:${treeRes.stderr}`);
    const treeForbidden = [];
    for (const line of treeRes.stdout.split('\n')) {
      const m = line.match(FORBIDDEN_RE);
      if (m) treeForbidden.push(m[0]);
    }
    const sourceForbidden = scanCrateSourcesForForbidden(CRATE_DIR_REL);

    const testRes = spawnSync('cargo', ['test', '--offline', '--locked', '--manifest-path', CRATE_TOML_REL], {
      cwd: ROOT, env, encoding: 'utf8', timeout: 180000,
    });
    if (testRes.status !== 0) throw new Error(`cargo_test_failed:${testRes.stdout}\n${testRes.stderr}`);

    const buildRes = spawnSync('cargo', ['build', '--offline', '--locked', '--manifest-path', CRATE_TOML_REL, '--bin', 'contracts_cli'], {
      cwd: ROOT, env, encoding: 'utf8', timeout: 180000,
    });
    if (buildRes.status !== 0) throw new Error(`cargo_build_failed:${buildRes.stderr}`);

    const binPath = path.join(tmpTarget, 'debug', process.platform === 'win32' ? 'contracts_cli.exe' : 'contracts_cli');
    const if08Res = spawnSync(binPath, ['if08-probe'], { cwd: ROOT, encoding: 'utf8', timeout: 30000 });
    if (if08Res.status !== 0) throw new Error(`if08_probe_exec_failed:${if08Res.stderr}`);
    const d17Res = spawnSync(binPath, ['d17-probe'], { cwd: ROOT, encoding: 'utf8', timeout: 30000 });
    if (d17Res.status !== 0) throw new Error(`d17_probe_exec_failed:${d17Res.stderr}`);

    return {
      crateCheck: {
        lock_exists: lockExists,
        tests_passed: testRes.status === 0,
        forbidden_source_matches: sourceForbidden,
        forbidden_tree_matches: treeForbidden,
      },
      if08Probe: JSON.parse(if08Res.stdout),
      d17Probe: JSON.parse(d17Res.stdout),
    };
  } finally {
    fs.rmSync(tmpTarget, { recursive: true, force: true });
  }
}

async function main() {
  const args = process.argv.slice(2);
  const writeMode = args.includes('--write');
  const revIdx = args.indexOf('--reviewer');
  const reviewer = revIdx >= 0 ? args[revIdx + 1] : null;

  const ap50201Summary = validateSliceReceipt(readJson(AP502_01_RECEIPT), { root: ROOT });
  const ifReg = readJson(IF_REG_REL);
  const m6Map = readJson(M6_MAP_REL);
  const wpDoc = readJson(WORK_PACKAGES_PATH);
  const decDoc = readJson(DECISIONS_PATH);

  const headSha = gitArgv(['rev-parse', 'HEAD']);
  const remoteSha = gitArgv(['rev-parse', 'origin/main']);
  const rawBranch = gitArgv(['rev-parse', '--abbrev-ref', 'HEAD']);
  const branch = rawBranch === 'HEAD' && headSha === remoteSha ? 'main' : rawBranch;
  const isAncestor = (anc, desc) => spawnSync('git', ['merge-base', '--is-ancestor', anc, desc], { cwd: ROOT }).status === 0;
  const hygiene = scanRepoHygiene();

  const { crateCheck, if08Probe, d17Probe } = runCrateVerification();

  const env = {
    branch,
    head_sha: headSha,
    remote_head_sha: remoteSha,
    ancestry_ok: isAncestor(AP502_01_SHA, headSha) && isAncestor(AP502_01_SHA, remoteSha),
    symlink_count: hygiene.symlinks.length,
    target_dir_count: hygiene.targetDirs.length,
  };

  const ctx = { ap50201Summary, ifReg, m6Map, wpDoc, decDoc, crateCheck, if08Probe, d17Probe, env };
  assertAp50202(ctx);
  const negControls = runNegativeControls(ctx);

  const existing = readJsonIf(OUT_REL);
  const finalReviewer = reviewer || (writeMode ? null : existing?.independent_review?.reviewer_conversation_id || null);

  if (writeMode) {
    const trackedInputs = [
      AP502_01_RECEIPT,
      IF_REG_REL,
      M6_MAP_REL,
      CRATE_TOML_REL,
      CRATE_LOCK_REL,
      `${CRATE_DIR_REL}/src/canonical.rs`,
      `${CRATE_DIR_REL}/src/projection.rs`,
      `${CRATE_DIR_REL}/src/placement.rs`,
      `${CRATE_DIR_REL}/src/lib.rs`,
      `${CRATE_DIR_REL}/src/main.rs`,
      VERIFIER_REL,
    ];
    const inputHashes = Object.fromEntries(trackedInputs.map(p => [p, sha256File(p)]));
    const receipt = {
      schema_version: '1.0',
      work_package: 'WP-502',
      slice_id: 'AP-502-02',
      work_id: 'AP-502-02-A',
      review_id: 'AP-502-02-B',
      integration_id: 'AP-502-02-C',
      status: finalReviewer ? 'independently_reviewed' : 'self_tested_candidate',
      logical_write_set: ['architecture/'],
      review_write_set: ['evidence/architecture-planning/AP-502-02/'],
      execution_baseline: AP502_01_SHA,
      command_binding_protocol: {
        type: 'argv_no_shell_interpolation',
        pinned_execution_head: AP502_01_SHA,
        adapter_path: VERIFIER_REL,
        tool_version: process.version,
        argv: ['node', VERIFIER_REL],
        cwd: 'Wild-Fusion',
        bounded_timeout_ms: 180000,
        input_hashes: inputHashes,
        expected_positive: 'IF-01..IF-10 acyclic registry verified, 17 disjoint M6 write sets verified, pure-Rust offline wf-architecture-contracts compiles & tests with -D warnings and 0 FORBIDDEN_RE, live IF-08 + D-17 probes pass, 11 M5+ decisions unselected, 8/8 negative controls',
        expected_negative: '8/8 injected negative controls rejected with exact semantic reason codes',
      },
      summary: {
        interfaces_locked_count: ifReg.interfaces.length,
        m6_work_packages_mapped: m6Map.m6_work_packages.length,
        if08_final_snapshot_sha256: if08Probe.final_snapshot_sha256,
        d17_blueprint_sha256: d17Probe.blueprint_sha256,
        d17_bit_exact_reload: d17Probe.bit_exact_reload,
        forbidden_dependency_matches: 0,
        negative_controls_passed: `${negControls.detected}/${negControls.total}`,
      },
      independent_review: finalReviewer
        ? {
            reviewer_conversation_id: finalReviewer,
            review_receipt_path: 'evidence/architecture-planning/AP-502-02/review-receipt.v1.0.json',
            verdict: 'independently_reviewed',
          }
        : null,
      external_spend_usd: 0,
      public_release_authorized: false,
      cap16_status: 'blocked',
    };
    fs.writeFileSync(path.join(ROOT, OUT_REL), JSON.stringify(receipt, null, 2) + '\n');
  }

  const onDisk = readJsonIf(OUT_REL);
  if (onDisk) {
    for (const [rel, expectedSha] of Object.entries(onDisk.command_binding_protocol?.input_hashes || {})) {
      const actual = sha256File(rel);
      if (actual !== expectedSha) throw new Error(`input_hash_drift:${rel}:got=${actual}:want=${expectedSha}`);
    }
  }

  console.log(JSON.stringify({
    tool: 'verify-ap-502-02-interfaces.mjs',
    wrote_files: writeMode,
    status: 'PASS',
    on_disk_status: onDisk?.status || null,
    git_check: { branch: env.branch, head_sha: env.head_sha, remote_head_sha: env.remote_head_sha, ancestry_verified: env.ancestry_ok },
    interfaces_verified: ifReg.interfaces.length,
    m6_wps_verified: m6Map.m6_work_packages.length,
    if08_probe: if08Probe,
    d17_probe: d17Probe,
    negative_controls: negControls,
  }, null, 2));
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().catch(err => { console.error(err); process.exit(1); });
}
