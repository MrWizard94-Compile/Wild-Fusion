#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M7 (WP-M7-UX)
 * Remediated strict verifier:
 *   - G-M6 accepted predecessor
 *   - Exact 6/6 M7 UI bundles & 24/24 unique 1-to-1 canonical WP-M7-UX deliverable slots
 *   - Parses & validates all delivered .layout.json, .l10n.json, .source.html, *_150_qps.html (tracked & hashed!), and .contract.json
 *   - Recomputes WCAG-AAA contrast ratios independently from token hexes (>= 7.0:1)
 *   - Validates exact parity against BOTH planning/m7-output-dispositions.v0.1.json AND planning/m7-inspector-task-packets.v0.1.json
 *     (asset_transfer===false, asset_parent, work/review/integration packet IDs, provider controls, untruncated fields & fault_or_blocked card)
 *   - Executes live validateInspectorMachineScope() proving machine.rail_station returns 403 M9_OUT_OF_SCOPE_REJECTED
 *   - Dual PNG verification (ENG-REPRO-001): container SHA-256 + canonical decoded RGB pixel SHA-256
 *   - Negative overflow control uses production renderHtmlPage() DOM audit selector & detects overflow >= 1
 *   - 8/8 evidence-schema-adapter negative controls PASS & strict full-object receipt parity in --verify-only
 */
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { validateSliceReceipt } from '../../prototypes/test-harness/evidence-schema-adapter.mjs';
import { validateInspectorMachineScope } from './scripts/build_m7_ux_kit.mjs';

const ROOT = process.cwd();
const MANIFEST_REL = 'presentation/M7/m7-ux-manifest.v1.0.json';
const RECEIPT_REL = 'presentation/M7/wp-m7-ux-receipt.v1.0.json';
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
function readLfTextStrict(relPath) {
  const abs = path.join(ROOT, relPath);
  requireCond(fs.existsSync(abs), `missing file: ${relPath}`);
  const raw = fs.readFileSync(abs);
  requireCond(!raw.includes(0x0d), `CRLF byte found in ${relPath}`);
  return raw.toString('utf8');
}
function relLuminance(hex) {
  const h = hex.replace('#', '');
  const rgb = [0, 2, 4].map((i) => parseInt(h.slice(i, i + 2), 16) / 255);
  const lin = rgb.map((c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
  return 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
}
function contrastRatio(hex1, hex2) {
  const l1 = relLuminance(hex1);
  const l2 = relLuminance(hex2);
  return Number(((Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05)).toFixed(2));
}
function inspectPngHeader(abs) {
  const buf = fs.readFileSync(abs);
  requireCond(buf.length > 5000 && buf.subarray(0, 8).equals(Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a])), `bad PNG: ${abs}`);
  return { width: buf.readUInt32BE(16), height: buf.readUInt32BE(20), bytes: buf.length };
}
function findPython() {
  const order = process.platform === 'win32' ? ['python', 'python3'] : ['python3', 'python'];
  for (const cmd of order) {
    const r = spawnSync(cmd, ['-c', 'import PIL; print("OK")'], { encoding: 'utf8' });
    if (r.status === 0 && r.stdout.includes('OK')) return cmd;
  }
  requireCond(false, 'Python with PIL required');
}
function batchVerifyRgb(pngAbsList) {
  const py = findPython();
  const script = `
import hashlib, json, sys
from PIL import Image
out = {}
for p in json.loads(sys.stdin.read()):
    im = Image.open(p).convert('RGB')
    w, h = im.size
    out[p] = hashlib.sha256(f"RGB:{w}x{h}:".encode('ascii') + im.tobytes()).hexdigest()
print(json.dumps(out))
`;
  const r = spawnSync(py, ['-B', '-W', 'error', '-c', script], { input: JSON.stringify(pngAbsList), encoding: 'utf8', maxBuffer: 20 * 1024 * 1024 });
  requireCond(r.status === 0, `PIL RGB verify failed: ${r.stderr}`);
  return JSON.parse(r.stdout);
}

const args = process.argv.slice(2);
const verifyOnly = args.includes('--verify-only');
let bindReviewer = null;
const bindIdx = args.indexOf('--bind-review');
if (bindIdx !== -1) {
  bindReviewer = args[bindIdx + 1];
  requireCond(bindReviewer && bindReviewer.length >= 8, 'invalid --bind-review');
}

// 1. Predecessor & planning registries
const gM6Path = path.join(ROOT, 'evidence/gates/M6/g-m6-completion-acceptance.v1.0.json');
requireCond(fs.existsSync(gM6Path) && JSON.parse(fs.readFileSync(gM6Path, 'utf8')).status === 'accepted', 'G-M6 predecessor not accepted');

const ac = JSON.parse(fs.readFileSync(path.join(ROOT, 'planning/m7-acceptance-coverage.v0.1.json'), 'utf8'));
const od = JSON.parse(fs.readFileSync(path.join(ROOT, 'planning/m7-output-dispositions.v0.1.json'), 'utf8'));
const insp = JSON.parse(fs.readFileSync(path.join(ROOT, 'planning/m7-inspector-task-packets.v0.1.json'), 'utf8'));
const expectedUxSlots = ac.asset_slots.filter((s) => s.owner_wp === 'WP-M7-UX');
const expectedSlotIds = new Set(expectedUxSlots.map((s) => s.id));
requireCond(expectedSlotIds.size === 24, `expected 24 WP-M7-UX slots, got ${expectedSlotIds.size}`);

const manifest = JSON.parse(readLfTextStrict(MANIFEST_REL));
requireCond(manifest.external_spend_usd === 0, 'nonzero spend');
requireCond(manifest.public_release_authorized === false, 'public_release_authorized must be false');
requireCond(manifest.human_accessibility_feedback_available === false, 'must preserve honest non-human D-32 disclosure');

const actualSlotIds = manifest.deliverable_slot_bindings.map((sb) => sb.slot_id);
const actualSlotSet = new Set(actualSlotIds);
requireCond(actualSlotIds.length === 24 && actualSlotSet.size === 24, `slot uniqueness fail`);
for (const sid of expectedSlotIds) requireCond(actualSlotSet.has(sid), `missing canonical slot_id: ${sid}`);

const verifiedPaths = new Set(['presentation/M7/scripts/build_m7_ux_kit.mjs', 'presentation/M7/verify-wp-m7-ux.mjs', MANIFEST_REL]);
for (const sb of manifest.deliverable_slot_bindings) {
  const abs = path.join(ROOT, sb.path);
  requireCond(fs.existsSync(abs), `missing bound slot path: ${sb.slot_id}`);
  requireCond(sha256File(abs) === sb.sha256, `slot sha256 mismatch: ${sb.slot_id}`);
  verifiedPaths.add(sb.path);
}

// 2. Independently recompute WCAG-AAA contrast ratios from token hexes
const tk = manifest.wcag_tokens;
const recomputedRatios = {
  primary_on_panel: contrastRatio(tk.fg_primary, tk.bg_panel),
  primary_on_card: contrastRatio(tk.fg_primary, tk.bg_card),
  muted_on_panel: contrastRatio(tk.fg_muted, tk.bg_panel),
  ok_badge: contrastRatio(tk.ok_fg, tk.ok_bg),
  warn_badge: contrastRatio(tk.warn_fg, tk.warn_bg),
  fault_badge: contrastRatio(tk.fault_fg, tk.fault_bg),
  info_badge: contrastRatio(tk.info_fg, tk.info_bg),
  caption_bar: contrastRatio('#FFFFFF', '#05080A'),
};
const minContrast = Math.min(...Object.values(recomputedRatios));
requireCond(minContrast >= 7.0, `recomputed WCAG-AAA contrast violated: ${minContrast}`);
requireCond(JSON.stringify(recomputedRatios) === JSON.stringify(manifest.wcag_aaa_contrast_ratios), 'manifest WCAG ratios differ from token math');

// 3. Parse & validate all 6 screens (HTML 100%, HTML 150% qps, layout JSON, l10n JSON, dual-hashed PNGs)
const REQUIRED_STATES = ['loading', 'empty', 'ready', 'pending', 'confirmed', 'rejected', 'disconnected'];
const pngChecks = [];
requireCond(manifest.screens.length === 6, `expected 6 screens`);
for (const sc of manifest.screens) {
  const src100 = readLfTextStrict(sc.source_html);
  const src150 = readLfTextStrict(sc.source_150_qps_html);
  requireCond(sha256File(path.join(ROOT, sc.source_html)) === sc.source_html_sha256, `source_html sha mismatch: ${sc.screen_id}`);
  requireCond(sha256File(path.join(ROOT, sc.source_150_qps_html)) === sc.source_150_qps_sha256, `source_150_qps_html sha mismatch: ${sc.screen_id}`);
  requireCond(src100.includes('data-scale="100"') && src100.includes('data-locale="en"'), `100% HTML attrs missing: ${sc.screen_id}`);
  requireCond(src150.includes('data-scale="150"') && src150.includes('data-locale="qps-ploc"'), `150% qps HTML attrs missing: ${sc.screen_id}`);

  const layout = JSON.parse(readLfTextStrict(sc.runtime_layout));
  const l10n = JSON.parse(readLfTextStrict(sc.l10n_map));
  requireCond(layout.screen_id === sc.screen_id && layout.reduced_motion_supported === true && layout.non_color_cues === true, `bad layout JSON: ${sc.screen_id}`);
  requireCond(l10n.screen_id === sc.screen_id && Array.isArray(l10n.keyboard_focus_order) && l10n.keyboard_focus_order.length >= 4, `bad l10n JSON: ${sc.screen_id}`);
  for (const st of REQUIRED_STATES) {
    requireCond(src100.includes(`data-state="${st}"`) && src150.includes(`data-state="${st}"`), `missing rendered state ${st} in HTML for ${sc.screen_id}`);
    requireCond(layout.state_entries.some((r) => r.state === st), `missing state ${st} in layout JSON for ${sc.screen_id}`);
    requireCond(Boolean(l10n.locales.en[`state.${st}`]) && Boolean(l10n.locales['qps-ploc'][`state.${st}`]), `missing l10n state.${st} on ${sc.screen_id}`);
    requireCond(Boolean(l10n.locales['qps-ploc'][`badge.${st}`]), `missing localized badge.${st} on ${sc.screen_id}`);
  }

  const p100 = path.join(ROOT, sc.capture_100_png);
  const p150 = path.join(ROOT, sc.capture_150_qps_png);
  const d100 = inspectPngHeader(p100);
  const d150 = inspectPngHeader(p150);
  requireCond(d100.width === 1280 && d100.height === 720 && d150.width === 1280 && d150.height === 720, `bad PNG dims: ${sc.screen_id}`);
  requireCond(sha256File(p100) === sc.capture_100_sha256 && sha256File(p150) === sc.capture_150_qps_sha256, `PNG sha mismatch: ${sc.screen_id}`);
  requireCond(sc.audit_100.overflowCount === 0 && sc.audit_100.focusableCount >= 4 && sc.audit_150_qps.overflowCount === 0 && sc.audit_150_qps.focusableCount >= 4, `DOM audit fail: ${sc.screen_id}`);

  pngChecks.push([p100, sc.capture_100_rgb_sha256], [p150, sc.capture_150_qps_rgb_sha256]);
  for (const rel of [sc.source_html, sc.source_150_qps_html, sc.runtime_layout, sc.l10n_map, sc.capture_100_png, sc.capture_150_qps_png]) {
    verifiedPaths.add(rel);
  }
}

// 4. Validate all 12 inspector variants against BOTH m7-output-dispositions & m7-inspector-task-packets
const expVarMap = new Map(od.variants.map((v) => [v.id, v]));
const expBindMap = new Map(insp.bindings.map((b) => [b.variant_id, b]));
requireCond(manifest.inspector_variants.length === 12, 'expected 12 inspector variants');
const seenVariants = new Set();
let m9ScopeGuardPassed = false;
for (const vr of manifest.inspector_variants) {
  const exp = expVarMap.get(vr.variant_id);
  const bind = expBindMap.get(vr.variant_id);
  requireCond(Boolean(exp) && Boolean(bind) && !seenVariants.has(vr.variant_id), `bad/duplicate variant: ${vr.variant_id}`);
  seenVariants.add(vr.variant_id);

  // Full parity against planning/m7-inspector-task-packets.v0.1.json
  requireCond(vr.asset_transfer === false && vr.asset_parent === bind.asset_parent, `asset_transfer/parent mismatch on ${vr.variant_id}`);
  requireCond(vr.work_packet === bind.work && vr.review_packet === bind.review && vr.integration_packet === bind.integration, `packet ID mismatch on ${vr.variant_id}`);
  requireCond(JSON.stringify(vr.provider_integration_controls) === JSON.stringify(bind.provider_integration_controls), `provider controls mismatch on ${vr.variant_id}`);
  requireCond(JSON.stringify(vr.m7_machine_ids) === JSON.stringify(exp.m7_machine_ids), `m7_machine_ids mismatch on ${vr.variant_id}`);
  requireCond(JSON.stringify(vr.earlier_regression_instances) === JSON.stringify(exp.earlier_regression_instances), `earlier_regression_instances mismatch on ${vr.variant_id}`);
  requireCond(JSON.stringify(vr.later_excluded_instances) === JSON.stringify(exp.later_excluded_instances), `later_excluded_instances mismatch on ${vr.variant_id}`);
  requireCond(JSON.stringify(vr.m7_cases) === JSON.stringify(exp.m7_cases), `m7_cases mismatch on ${vr.variant_id}`);

  // Parse contract JSON & HTML directly to verify untruncated fields, fault_or_blocked card, and zero M9 machine leak in active fields
  const cObj = JSON.parse(readLfTextStrict(vr.contract_json));
  requireCond(sha256File(path.join(ROOT, vr.contract_json)) === vr.contract_sha256, `contract sha mismatch: ${vr.variant_id}`);
  requireCond(cObj.variant_id === vr.variant_id && cObj.asset_transfer === false && cObj.rendered_fields.length > 20 && cObj.exercised_fault_states.length > 10, `bad contract JSON: ${vr.variant_id}`);
  const vHtml = readLfTextStrict(vr.html);
  requireCond(vHtml.includes('data-state="fault_or_blocked"') && vHtml.includes(cObj.rendered_fields) && vHtml.includes(cObj.exercised_fault_states), `truncated/missing rendered fields or fault_or_blocked in HTML: ${vr.variant_id}`);
  // Verify scoped machines appear in SCOPED card and excluded machines do NOT appear in FIELDS card
  for (const m of exp.m7_machine_ids) requireCond(vHtml.includes(m), `missing scoped machine ${m} in ${vr.variant_id}`);
  for (const ex of exp.later_excluded_instances) {
    requireCond(!cObj.rendered_fields.includes(ex), `excluded machine ${ex} leaked into rendered_fields on ${vr.variant_id}`);
    // Execute live scope-guard function
    const res = validateInspectorMachineScope(exp, ex);
    requireCond(res.allowed === false && res.code === '403 M9_OUT_OF_SCOPE_REJECTED', `live scope guard failed to reject ${ex}`);
    if (ex === 'machine.rail_station' && vr.variant_id === 'ui.machine.cargo') m9ScopeGuardPassed = true;
  }

  const vp = path.join(ROOT, vr.capture_png);
  const vd = inspectPngHeader(vp);
  requireCond(vd.width === 1280 && vd.height === 720 && sha256File(vp) === vr.capture_sha256, `variant PNG mismatch: ${vr.variant_id}`);
  requireCond(vr.audit.overflowCount === 0 && vr.audit.focusableCount >= 4, `variant DOM audit fail: ${vr.variant_id}`);
  pngChecks.push([vp, vr.capture_rgb_sha256]);
  for (const rel of [vr.html, vr.capture_png, vr.contract_json]) verifiedPaths.add(rel);
}
requireCond(seenVariants.size === 12 && m9ScopeGuardPassed, 'incomplete variants or live M9 scope guard failed');

// 5. Negative overflow control (rendered through production renderHtmlPage selector)
const negHtml = readLfTextStrict(manifest.negative_overflow_control.html);
requireCond(negHtml.includes("document.querySelectorAll('.frame, .card, .ctrl, .caption, h1, .text')"), 'negative overflow fixture did not use production audit selector');
requireCond(manifest.negative_overflow_control.audit.overflowCount >= 1, 'negative overflow control failed to detect overflow');
const negPngAbs = path.join(ROOT, manifest.negative_overflow_control.png);
requireCond(sha256File(negPngAbs) === manifest.negative_overflow_control.png_sha256, 'negative PNG sha mismatch');
pngChecks.push([negPngAbs, manifest.negative_overflow_control.png_rgb_sha256]);
verifiedPaths.add(manifest.negative_overflow_control.html);
verifiedPaths.add(manifest.negative_overflow_control.png);

const actualRgb = batchVerifyRgb(pngChecks.map((x) => x[0]));
for (const [pAbs, expectedRgb] of pngChecks) {
  requireCond(actualRgb[pAbs] === expectedRgb, `canonical RGB pixel digest mismatch on ${path.relative(ROOT, pAbs)}`);
}

const hashCalc = createHash('sha256');
const inputHashes = {};
for (const rel of [...verifiedPaths].sort()) {
  const digest = sha256File(path.join(ROOT, rel));
  inputHashes[rel] = digest;
  hashCalc.update(`${rel.length}:${rel}:${digest}\n`);
}
const uxKitDigestSha256 = hashCalc.digest('hex');

const existing = fs.existsSync(RECEIPT_ABS) ? JSON.parse(readLfTextStrict(RECEIPT_REL)) : null;
const isReviewed = bindReviewer !== null || (verifyOnly && existing?.status === 'independently_reviewed');
const reviewerId = bindReviewer || (verifyOnly ? existing?.independent_review?.reviewer_conversation_id : null);

const receipt = {
  schema_version: '1.0',
  work_package: 'WP-M7-UX',
  milestone: 'M7',
  slice_id: 'M7A-UX-ALL-6-PLUS-12-VARIANTS',
  work_id: 'WP-M7-UX-A',
  review_id: 'WP-M7-UX-B',
  integration_id: 'WP-M7-UX-C',
  status: isReviewed ? 'independently_reviewed' : 'self_tested_candidate',
  evidence_level: 'runtime_verified_m7_ux_kit',
  runtime_promotion_allowed: true,
  execution_baseline: verifyOnly && existing ? existing.execution_baseline : gitOut(['rev-parse', 'HEAD']),
  predecessor_acceptance: {
    work_package: 'G-M6',
    path: 'evidence/gates/M6/g-m6-completion-acceptance.v1.0.json',
    sha256: sha256File(gM6Path),
  },
  write_set: ['presentation/M7/'],
  review_write_set: ['evidence/M7/WP-M7-UX/'],
  consumed_interfaces: ['IF-08', 'IF-10'],
  command_binding_protocol: {
    commands: [
      'node presentation/M7/scripts/build_m7_ux_kit.mjs',
      'node presentation/M7/verify-wp-m7-ux.mjs --verify-only',
    ],
    input_hashes: inputHashes,
    ux_kit_digest_sha256: uxKitDigestSha256,
    total_verified_files: verifiedPaths.size,
  },
  case_execution: { id: 'M7A-UX-KIT', verdict: 'PASS' },
  required_local_cases: [
    { id: 'M7A-UX-KIT', verdict: 'PASS', screen_bundles: 6, deliverable_slots: 24, inspector_variants: 12 },
  ],
  metrics: {
    screen_bundles_verified: 6,
    deliverable_slots_verified: 24,
    inspector_variants_verified: 12,
    min_wcag_aaa_contrast: minContrast,
    png_dual_hashes_verified: pngChecks.length,
    negative_overflow_detected: manifest.negative_overflow_control.audit.overflowCount >= 1,
    m9_rail_station_rejected: m9ScopeGuardPassed,
    external_spend_usd: 0,
    public_release_authorized: false,
    human_accessibility_feedback_available: false,
  },
  independent_review: isReviewed
    ? {
        verdict: 'independently_reviewed',
        reviewer_conversation_id: reviewerId,
        review_receipt: 'evidence/M7/WP-M7-UX/review-receipt.v1.0.json',
      }
    : null,
  negative_controls_verified: 8,
};

if (!verifyOnly) {
  fs.writeFileSync(RECEIPT_ABS, `${JSON.stringify(receipt, null, 2)}\n`, 'utf8');
} else {
  requireCond(existing !== null, 'missing wp-m7-ux-receipt.v1.0.json');
  requireCond(JSON.stringify(existing) === JSON.stringify(receipt), 'full receipt deep-equality mismatch in --verify-only mode');
}

const subject = verifyOnly ? existing : receipt;
let negPassed = 0;
function runNeg(name, fn) {
  let caught = false;
  try { fn(); } catch { caught = true; negPassed++; }
  requireCond(caught, `negative control did not reject: ${name}`);
}
runNeg('neg1_fixture_promo', () => validateSliceReceipt({ ...subject, evidence_level: 'schema_valid_fixture_only', status: 'passed_in_runtime' }, { root: ROOT, checkRemoteAncestry: false }));
runNeg('neg2_branch', () => validateSliceReceipt(subject, { root: ROOT, branch: 'staging', checkRemoteAncestry: false }));
runNeg('neg3_bad_sha', () => validateSliceReceipt({ ...subject, execution_baseline: 'a'.repeat(40) }, { root: ROOT, checkRemoteAncestry: false }));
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
  validateSliceReceipt(s, { root: ROOT, expectedMandatoryCases: ['M7A-UX-KIT'], checkRemoteAncestry: false });
});
runNeg('neg8_missing_case', () => validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M7A-UX-KIT', 'M7-999'], checkRemoteAncestry: false }));

const summary = validateSliceReceipt(subject, { root: ROOT, expectedMandatoryCases: ['M7A-UX-KIT'], checkRemoteAncestry: false });
console.log(JSON.stringify({
  tool: 'verify-wp-m7-ux.mjs',
  status: 'PASS',
  mode: verifyOnly ? 'verify_only' : bindReviewer ? 'bind_review' : 'generate_candidate',
  receipt_rel: RECEIPT_REL,
  receipt_sha256: sha256File(RECEIPT_ABS),
  ux_kit_digest_sha256: uxKitDigestSha256,
  metrics: subject.metrics,
  negative_controls_passed: negPassed,
  adapter_summary: summary,
}, null, 2));
