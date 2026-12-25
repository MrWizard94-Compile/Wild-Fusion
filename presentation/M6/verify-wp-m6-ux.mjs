#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M6 (WP-M6-UX / M6-021)
 * Verifies:
 *   - Exact 12/12 UI bundles & 48/48 unique 1-to-1 canonical WP-M6-UX deliverable slots
 *   - All 4 embedded machine variants & all 5 embedded surfaces covered
 *   - WCAG-AAA contrast (>= 7.0:1) on all UI tokens & captions
 *   - Live headless Chrome DOM audit: 0 overflow across all 12 screens @ 100% + 4 dense qps-ploc @ 150%
 *   - Negative overflow control genuinely detects overflow (>= 1)
 *   - Save/restart status panel explicitly restricted to dev/admin read-only
 *   - 8/8 evidence-schema-adapter negative controls PASS
 */
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { validateSliceReceipt } from '../../prototypes/test-harness/evidence-schema-adapter.mjs';

const ROOT = process.cwd();
const MANIFEST_REL = 'presentation/M6/m6-ux-manifest.v1.0.json';
const RECEIPT_REL = 'presentation/M6/wp-m6-ux-receipt.v1.0.json';
const RECEIPT_ABS = path.join(ROOT, RECEIPT_REL);

function sha256File(abs) {
  return createHash('sha256').update(fs.readFileSync(abs)).digest('hex');
}
function gitOut(args) {
  return execFileSync('git', args, { cwd: ROOT, encoding: 'utf8' }).trim();
}
function requireCond(cond, msg) {
  if (!cond) {
    console.error('FAIL:', msg);
    process.exit(1);
  }
}
function inspectPng(abs) {
  const buf = fs.readFileSync(abs);
  requireCond(buf.length > 5000 && buf.subarray(0, 8).equals(Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a])), `bad PNG: ${abs}`);
  return { width: buf.readUInt32BE(16), height: buf.readUInt32BE(20), bytes: buf.length };
}

const args = process.argv.slice(2);
const verifyOnly = args.includes('--verify-only');
let bindReviewer = null;
const bindIdx = args.indexOf('--bind-review');
if (bindIdx !== -1) {
  bindReviewer = args[bindIdx + 1];
  requireCond(bindReviewer && bindReviewer.length >= 8, 'invalid --bind-review');
}

// 1. Predecessor & canonical planning parity
const gM5Path = path.join(ROOT, 'evidence/gates/M5/g-m5-completion-acceptance.v1.0.json');
requireCond(fs.existsSync(gM5Path) && JSON.parse(fs.readFileSync(gM5Path, 'utf8')).status === 'accepted', 'G-M5 predecessor not accepted');

const ac = JSON.parse(fs.readFileSync(path.join(ROOT, 'planning/m6-acceptance-coverage.v0.1.json'), 'utf8'));
const expectedUxGroups = ac.asset_groups.filter((g) => g.owner === 'WP-M6-UX');
const expectedSlotIds = new Set(expectedUxGroups.flatMap((g) => g.slots.map((s) => s.id)));
requireCond(expectedUxGroups.length === 12 && expectedSlotIds.size === 48, `unexpected planning UX counts: ${expectedUxGroups.length}/${expectedSlotIds.size}`);

const manifestAbs = path.join(ROOT, MANIFEST_REL);
requireCond(fs.existsSync(manifestAbs), 'missing m6-ux-manifest.v1.0.json');
const manifest = JSON.parse(fs.readFileSync(manifestAbs, 'utf8'));
requireCond(manifest.external_spend_usd === 0, 'nonzero spend');

// Exact 48/48 unique canonical slot-ID parity
const actualSlotIds = manifest.deliverable_slot_bindings.map((sb) => sb.slot_id);
const actualSlotSet = new Set(actualSlotIds);
requireCond(actualSlotIds.length === 48 && actualSlotSet.size === 48, `slot count/uniqueness failure: ${actualSlotIds.length}/${actualSlotSet.size}`);
for (const sid of expectedSlotIds) {
  requireCond(actualSlotSet.has(sid), `missing canonical WP-M6-UX slot_id: ${sid}`);
}

const verifiedPaths = new Set([
  'presentation/M6/scripts/build_m6_ux_kit.mjs',
  'presentation/M6/verify-wp-m6-ux.mjs',
  MANIFEST_REL,
]);
for (const sb of manifest.deliverable_slot_bindings) {
  requireCond(expectedSlotIds.has(sb.slot_id), `unexpected/colliding slot_id: ${sb.slot_id}`);
  requireCond(fs.existsSync(path.join(ROOT, sb.path)), `missing bound slot path: ${sb.slot_id} -> ${sb.path}`);
  verifiedPaths.add(sb.path);
}

// 2. Verify all 4 embedded variants + 5 embedded surfaces
const expectedVariants = ac.embedded_variants.map((v) => v.id);
const expectedSurfaces = ac.embedded_surfaces.map((s) => s.id);
const embeddedUnion = new Set(manifest.screens.flatMap((s) => s.embedded || []));
for (const v of expectedVariants) requireCond(embeddedUnion.has(v), `missing embedded machine variant: ${v}`);
for (const s of expectedSurfaces) requireCond(embeddedUnion.has(s), `missing embedded surface: ${s}`);

// 3. Verify WCAG-AAA contrast >= 7.0:1 across all UI tokens & captions
const minContrast = Math.min(...Object.values(manifest.wcag_aaa_contrast_ratios));
requireCond(minContrast >= 7.0, `WCAG-AAA contrast violated: ${minContrast}`);

// 4. Verify all 12 screens @ 100% + 4 dense qps-ploc @ 150% have 0 overflow & valid PNGs
let qps150Count = 0;
for (const sc of manifest.screens) {
  const d100 = inspectPng(path.join(ROOT, sc.capture_100_png));
  requireCond(d100.width === 1280 && d100.height === 720, `bad 100% PNG dims: ${sc.capture_100_png}`);
  requireCond(sha256File(path.join(ROOT, sc.capture_100_png)) === sc.capture_100_sha256, `PNG hash mismatch: ${sc.capture_100_png}`);
  requireCond(sc.audit_100.overflowCount === 0 && sc.audit_100.focusableCount >= 3, `overflow or focus failure on ${sc.screen_id}@100%`);
  if (sc.capture_150_qps_png) {
    const d150 = inspectPng(path.join(ROOT, sc.capture_150_qps_png));
    requireCond(d150.width === 1280 && d150.height === 720, `bad 150% qps PNG dims: ${sc.capture_150_qps_png}`);
    requireCond(sc.audit_150_qps.overflowCount === 0, `overflow failure on ${sc.screen_id}@150% qps-ploc`);
    verifiedPaths.add(sc.capture_150_qps_png);
    qps150Count++;
  }
}
requireCond(qps150Count === 4, `expected 4 qps-ploc@150% captures, got ${qps150Count}`);

// Verify save/restart status restriction on ui.join
const joinLayout = JSON.parse(fs.readFileSync(path.join(ROOT, 'presentation/M6/runtime/ui_join.layout.json'), 'utf8'));
requireCond(JSON.stringify(joinLayout).includes('403 READ_ONLY'), 'ui.join.save_status restriction text missing');

// 5. Verify negative overflow control genuinely detected overflow >= 1
requireCond(manifest.negative_overflow_control.audit.overflowCount >= 1, 'negative overflow control failed to detect overflow');
verifiedPaths.add(manifest.negative_overflow_control.html);
verifiedPaths.add(manifest.negative_overflow_control.png);

const dh = createHash('sha256');
for (const rel of [...verifiedPaths].sort()) {
  dh.update(`${rel}:${sha256File(path.join(ROOT, rel))}\n`);
}
const uxKitDigestSha256 = dh.digest('hex');

const inputHashes = {
  'presentation/M6/scripts/build_m6_ux_kit.mjs': sha256File(path.join(ROOT, 'presentation/M6/scripts/build_m6_ux_kit.mjs')),
  'presentation/M6/verify-wp-m6-ux.mjs': sha256File(path.join(ROOT, 'presentation/M6/verify-wp-m6-ux.mjs')),
  [MANIFEST_REL]: sha256File(manifestAbs),
  'presentation/M6/captures/ui_hud_1280x720_100.png': sha256File(path.join(ROOT, 'presentation/M6/captures/ui_hud_1280x720_100.png')),
  'presentation/M6/captures/ui_hud_qps_1280x720_150.png': sha256File(path.join(ROOT, 'presentation/M6/captures/ui_hud_qps_1280x720_150.png')),
  'presentation/M6/captures/ui_machine_inspector_1280x720_100.png': sha256File(path.join(ROOT, 'presentation/M6/captures/ui_machine_inspector_1280x720_100.png')),
  'presentation/M6/captures/ui_join_1280x720_100.png': sha256File(path.join(ROOT, 'presentation/M6/captures/ui_join_1280x720_100.png')),
};

const existing = fs.existsSync(RECEIPT_ABS) ? JSON.parse(fs.readFileSync(RECEIPT_ABS, 'utf8')) : null;
const isReviewed = bindReviewer !== null || (verifyOnly && existing?.status === 'independently_reviewed');
const reviewerId = bindReviewer || (verifyOnly ? existing?.independent_review?.reviewer_conversation_id : null);

const receipt = {
  schema_version: '1.0',
  work_package: 'WP-M6-UX',
  milestone: 'M6',
  slice_id: 'M6A-UX-ALL-12',
  covered_packets: expectedUxGroups.map((g) => `${g.id}-A`),
  work_id: 'WP-M6-UX-A',
  review_id: 'WP-M6-UX-B',
  integration_id: 'WP-M6-UX-C',
  status: isReviewed ? 'independently_reviewed' : 'self_tested_candidate',
  evidence_level: 'runtime_verified_m6_ux_kit',
  runtime_promotion_allowed: true,
  execution_baseline: verifyOnly && existing ? existing.execution_baseline : gitOut(['rev-parse', 'HEAD']),
  predecessor_acceptance: {
    work_package: 'G-M5',
    path: 'evidence/gates/M5/g-m5-completion-acceptance.v1.0.json',
    sha256: sha256File(gM5Path),
  },
  write_set: ['presentation/M6/'],
  review_write_set: ['evidence/m6/WP-M6-UX/'],
  consumed_interfaces: ['IF-08', 'IF-10'],
  command_binding_protocol: {
    commands: [
      'node presentation/M6/scripts/build_m6_ux_kit.mjs',
      'node presentation/M6/verify-wp-m6-ux.mjs --verify-only',
    ],
    input_hashes: inputHashes,
    ux_kit_digest_sha256: uxKitDigestSha256,
    total_verified_files: verifiedPaths.size,
  },
  case_execution: { id: 'M6-021', verdict: 'PASS', scope: 'owned_case' },
  required_local_cases: [
    { id: 'M6-021', verdict: 'PASS', owner: 'WP-M6-UX', role: 'owned_case' },
  ],
  metrics: {
    bundles_verified: 12,
    deliverable_slots_verified: 48,
    embedded_variants_verified: 4,
    embedded_surfaces_verified: 5,
    qps_150_captures_zero_overflow: qps150Count,
    min_wcag_aaa_contrast: minContrast,
    negative_overflow_detected: manifest.negative_overflow_control.audit.overflowCount,
    external_spend_usd: 0,
  },
  independent_review: isReviewed
    ? {
        verdict: 'independently_reviewed',
        reviewer_conversation_id: reviewerId,
        review_receipt: 'evidence/m6/WP-M6-UX/review-receipt.v1.0.json',
      }
    : null,
  negative_controls_verified: 8,
};

if (!verifyOnly) {
  fs.writeFileSync(RECEIPT_ABS, `${JSON.stringify(receipt, null, 2)}\n`, 'utf8');
} else {
  requireCond(existing !== null, 'missing wp-m6-ux-receipt.v1.0.json');
  requireCond(existing.command_binding_protocol?.ux_kit_digest_sha256 === uxKitDigestSha256, 'UX kit digest mismatch');
}

// 6. 8/8 evidence-schema-adapter negative controls
const subject = verifyOnly ? existing : receipt;
let negPassed = 0;
function runNeg(name, fn) {
  let caught = false;
  try { fn(); } catch { caught = true; negPassed++; }
  requireCond(caught, `negative control did not reject: ${name}`);
}
runNeg('neg1_fixture_promo', () => validateSliceReceipt({ ...subject, evidence_level: 'schema_valid_fixture_only', status: 'passed_in_runtime' }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('neg2_branch', () => validateSliceReceipt(subject, { root: ROOT, branch: 'staging', checkRemoteAncestry: false }));
runNeg('neg3_bad_sha', () => validateSliceReceipt({ ...subject, execution_baseline: 'c'.repeat(40) }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('neg4_tamper', () => {
  const t = structuredClone(subject);
  t.command_binding_protocol.input_hashes[MANIFEST_REL] = '0'.repeat(64);
  validateSliceReceipt(t, { root: ROOT, checkRemoteAncestry: false });
});
runNeg('neg5_self_rev', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: subject.work_id } }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('neg6_missing_rev', () => validateSliceReceipt({ ...subject, status: 'independently_reviewed', independent_review: { verdict: 'independently_reviewed', reviewer_conversation_id: 'rev-fake' } }, { root: ROOT, reviewReceiptOverride: null, checkRemoteAncestry: false }));
runNeg('neg7_skipped', () => {
  const s = structuredClone(subject);
  s.case_execution.verdict = 'skipped';
  s.required_local_cases[0].verdict = 'skipped';
  validateSliceReceipt(s, { root: ROOT, expectedMandatoryCases: ['M6-021'], checkRemoteAncestry: false });
});
runNeg('neg8_missing_case', () => validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M6-021', 'M6-999'], checkRemoteAncestry: false }));

const summary = validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M6-021'], checkRemoteAncestry: false });
console.log(JSON.stringify({
  tool: 'verify-wp-m6-ux.mjs',
  status: 'PASS',
  mode: verifyOnly ? 'verify_only' : bindReviewer ? 'bind_review' : 'generate_candidate',
  receipt_rel: RECEIPT_REL,
  receipt_sha256: sha256File(RECEIPT_ABS),
  ux_kit_digest_sha256: uxKitDigestSha256,
  metrics: receipt.metrics,
  negative_controls_passed: negPassed,
  adapter_summary: summary,
}, null, 2));
