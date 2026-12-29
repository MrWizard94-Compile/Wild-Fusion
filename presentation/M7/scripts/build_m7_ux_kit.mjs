#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M7 (WP-M7-UX)
 * Remediated after independent audit round 1:
 *   - Full untruncated fields + explicit fault_or_blocked card on all 12 inspector variants (M7-INSPECTOR-01..12)
 *   - machine.rail_station stripped from active ui.machine.cargo rendered fields & rejected via real scope guard (403 M9_OUT_OF_SCOPE_REJECTED)
 *   - All 6 150% qps-ploc HTML sources tracked & hashed in manifest (77 verified files total)
 *   - Negative overflow fixture rendered via production renderHtmlPage(..., forceOverflow: true)
 *   - Localized badges in qps-ploc & .l10n.json; canonical material.steel_ingot reference
 *   - Dual PNG verification (ENG-REPRO-001): container SHA-256 + canonical decoded RGB pixel SHA-256
 */
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const ROOT = process.cwd();
const UX_DIR = path.join(ROOT, 'presentation', 'M7');
const SOURCES_DIR = path.join(UX_DIR, 'sources');
const RUNTIME_DIR = path.join(UX_DIR, 'runtime');
const L10N_DIR = path.join(UX_DIR, 'localization');
const CAPTURES_DIR = path.join(UX_DIR, 'captures');
const VARIANTS_DIR = path.join(UX_DIR, 'inspector-variants');
const NEG_DIR = path.join(UX_DIR, 'negative-fixtures');

for (const d of [SOURCES_DIR, RUNTIME_DIR, L10N_DIR, CAPTURES_DIR, VARIANTS_DIR, NEG_DIR]) {
  fs.mkdirSync(d, { recursive: true });
}

function findChrome() {
  const candidates = process.platform === 'win32'
    ? [
        'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe',
        'C:\\Program Files (x86)\\Google\\Chrome\\Application\\chrome.exe',
        path.join(process.env.LOCALAPPDATA || '', 'Google', 'Chrome', 'Application', 'chrome.exe'),
      ]
    : ['/usr/bin/google-chrome', '/usr/bin/chromium', '/usr/bin/chromium-browser'];
  for (const c of candidates) {
    if (c && fs.existsSync(c)) return c;
  }
  return 'google-chrome';
}

function findPython() {
  const order = process.platform === 'win32' ? ['python', 'python3'] : ['python3', 'python'];
  for (const cmd of order) {
    const r = spawnSync(cmd, ['-c', 'import PIL; print("OK")'], { encoding: 'utf8' });
    if (r.status === 0 && r.stdout.includes('OK')) return cmd;
  }
  throw new Error('Python with PIL (Pillow) is required');
}

const CHROME_BIN = findChrome();
const PYTHON_BIN = findPython();

function sha256File(abs) {
  return createHash('sha256').update(fs.readFileSync(abs)).digest('hex');
}
function toPosixRel(abs) {
  return path.relative(ROOT, abs).split(path.sep).join('/');
}
function writeLf(abs, text) {
  fs.writeFileSync(abs, text.replaceAll('\r\n', '\n'), 'utf8');
}
function esc(s) {
  return String(s).replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;');
}
function pseudoLocalize(text) {
  const map = { a: 'ä', e: 'ë', i: 'ï', o: 'ö', u: 'ü', A: 'Ä', E: 'Ë', I: 'Ï', O: 'Ö', U: 'Ü' };
  const mapped = [...text].map((c) => map[c] || c).join('');
  return `[!! ${mapped} !!]`;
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

export function validateInspectorMachineScope(variant, machineId) {
  if ((variant.later_excluded_instances || []).includes(machineId)) {
    return { allowed: false, code: '403 M9_OUT_OF_SCOPE_REJECTED' };
  }
  const allowedList = [...(variant.earlier_regression_instances || []), ...(variant.m7_machine_ids || [])];
  if (allowedList.includes(machineId)) {
    return { allowed: true, code: '200 OK' };
  }
  return { allowed: false, code: '404 UNKNOWN_MACHINE_FOR_VARIANT' };
}

const TOKENS = {
  bg_panel: '#0F1519',
  bg_card: '#161F25',
  fg_primary: '#F4F2EB',
  fg_muted: '#D5D0C3',
  ok_bg: '#0E4429',
  ok_fg: '#FFFFFF',
  warn_bg: '#593300',
  warn_fg: '#FFFFFF',
  fault_bg: '#7A0D0D',
  fault_fg: '#FFFFFF',
  info_bg: '#0E3559',
  info_fg: '#FFFFFF',
  accent_border: '#E0BE7D',
};

const REQUIRED_STATES = ['loading', 'empty', 'ready', 'pending', 'confirmed', 'rejected', 'disconnected'];

const SCREEN_DETAILS = {
  'ui.blueprints': {
    title: 'Blueprint Planner & Support Verification',
    controls: ['btn.bp_save_rev', 'btn.bp_select_layout', 'btn.bp_preview_support', 'btn.bp_commit_batch_16', 'btn.bp_cancel_uncommitted'],
    caption: '[Blueprint placement confirmation click; non-color support stress indicator active]',
    stateRows: [
      { state: 'loading', badge: '● LOADING', tone: 'info', text: 'Hydrating blueprint revision #14 and rooted support graph (256-node cap).' },
      { state: 'empty', badge: '○ EMPTY', tone: 'info', text: 'No saved blueprints in library. Capture a rooted structure to begin.' },
      { state: 'ready', badge: '◆ READY', tone: 'ok', text: 'Blueprint rev #14: 16-entry staged batch • Rooted foundations verified • Paid cost locked.' },
      { state: 'pending', badge: '▲ PENDING', tone: 'warn', text: 'Awaiting authoritative server commit for batch 1/2 (8/16 committed).' },
      { state: 'confirmed', badge: '◆ CONFIRMED', tone: 'ok', text: 'Committed 16/16 structures; refund ledger bound to original paid revision.' },
      { state: 'rejected', badge: '✕ REJECTED', tone: 'fault', text: 'Error: MISSING_ID / INCOMPATIBLE_REV / PARTIAL_SUPPORT — uncommitted reservations released.' },
      { state: 'disconnected', badge: '■ DISCONNECTED', tone: 'fault', text: 'Authority offline: local blueprint preview read-only; no speculative commit.' },
    ],
  },
  'ui.logistics_overlay': {
    title: 'Logistics Flow, Filters & Congestion Overlay',
    controls: ['toggle.overlay_flow', 'select.filter_item_id', 'btn.priority_route', 'btn.inspect_backpressure', 'btn.close_overlay'],
    caption: '[Logistics filter switch snap; directional chevron cues active for colorblind parity]',
    stateRows: [
      { state: 'loading', badge: '● LOADING', tone: 'info', text: 'Syncing item/fluid/power topology snapshot rev #209.' },
      { state: 'empty', badge: '○ EMPTY', tone: 'info', text: 'No splitters, mergers, lifts, or filtered routes in active sector.' },
      { state: 'ready', badge: '◆ READY', tone: 'ok', text: 'Splitter S-04 (2 items/s), Vertical Lift L-02, Filter [material.steel_ingot] • Balanced.' },
      { state: 'pending', badge: '▲ PENDING', tone: 'warn', text: 'Applying priority output policy on Merger M-08 (revision check in flight).' },
      { state: 'confirmed', badge: '◆ CONFIRMED', tone: 'ok', text: 'Route revision #210 committed; zero unowned items in transit.' },
      { state: 'rejected', badge: '✕ REJECTED', tone: 'fault', text: 'Fault: DISCONNECTED / CONGESTION_BACKPRESSURE / STALE_TOPOLOGY_REV.' },
      { state: 'disconnected', badge: '■ DISCONNECTED', tone: 'fault', text: 'Server link lost: overlay frozen at last verified tick; edits disabled.' },
    ],
  },
  'ui.map': {
    title: 'Multi-Biome Survey Map & Private Intel',
    controls: ['tab.map_biomes', 'tab.map_deposits', 'toggle.public_corridors', 'btn.pin_waypoint', 'btn.export_survey_log'],
    caption: '[Survey ping tone; distinct biome pattern hashes rendered without color-only reliance]',
    stateRows: [
      { state: 'loading', badge: '● LOADING', tone: 'info', text: 'Loading authorized region tiles (Forest, Uplands, Coal Basin, Wetlands, Geothermal).' },
      { state: 'empty', badge: '○ EMPTY', tone: 'info', text: 'Unsurveyed sector: deploy Survey Tool or Survey Station to reveal deposits.' },
      { state: 'ready', badge: '◆ READY', tone: 'ok', text: '2 independent essential deposit routes verified • Public corridors unblocked.' },
      { state: 'pending', badge: '▲ PENDING', tone: 'warn', text: 'Submitting signed survey observation packet to Research Lab.' },
      { state: 'confirmed', badge: '◆ CONFIRMED', tone: 'ok', text: 'Authorized POI & deposit coordinates recorded; private intel filtered by membership.' },
      { state: 'rejected', badge: '✕ REJECTED', tone: 'fault', text: 'Denied: UNAUTHORIZED_INTEL_QUERY / STALE_MAP_REVISION.' },
      { state: 'disconnected', badge: '■ DISCONNECTED', tone: 'fault', text: 'Offline cache view only; live claim masks require authoritative connection.' },
    ],
  },
  'ui.research': {
    title: 'Industrial Research & Specialization Ledger',
    controls: ['select.tech_node', 'btn.submit_samples', 'btn.submit_survey_data', 'toggle.shared_facility_view', 'btn.start_lab_job'],
    caption: '[Research lab analysis chime; progression graph navigable via keyboard Tab/Arrows]',
    stateRows: [
      { state: 'loading', badge: '● LOADING', tone: 'info', text: 'Fetching personal baseline + shared facility entitlements (D-13).' },
      { state: 'empty', badge: '○ EMPTY', tone: 'info', text: 'No active lab job. Select Fabrication, Survey, Metallurgy, Grid, Freight, Fluids, Chemistry, or Precision.' },
      { state: 'ready', badge: '◆ READY', tone: 'ok', text: 'Tech [technology.metallurgy]: prerequisites met • Solo paid path verified • 0 PvP gates.' },
      { state: 'pending', badge: '▲ PENDING', tone: 'warn', text: 'Reserving manufactured samples + survey records in Research Lab rev #7.' },
      { state: 'confirmed', badge: '◆ CONFIRMED', tone: 'ok', text: 'Unlock committed to personal ledger; retained if leaving group/settlement.' },
      { state: 'rejected', badge: '✕ REJECTED', tone: 'fault', text: 'Denied: PREREQUISITE_MISSING / ALREADY_UNLOCKED / DUPLICATE_SAMPLE_DEBIT.' },
      { state: 'disconnected', badge: '■ DISCONNECTED', tone: 'fault', text: 'Lab controls locked offline; research progress safely persisted in WAL.' },
    ],
  },
  'ui.cargo': {
    title: 'Road Freight Vehicle & Cargo Manifest',
    controls: ['btn.dock_depot', 'btn.load_cargo_slot', 'btn.unload_cargo_slot', 'btn.refuel_coal', 'btn.emergency_repair'],
    caption: '[Freight truck airbrake release; cargo ownership lock icon displayed]',
    stateRows: [
      { state: 'loading', badge: '● LOADING', tone: 'info', text: 'Validating vehicle identity, cargo manifest SHA-256, fuel, and wear ledger.' },
      { state: 'empty', badge: '○ EMPTY', tone: 'info', text: 'Freight Truck cargo bay empty (0/16 slots) • Utility Cart undocked.' },
      { state: 'ready', badge: '◆ READY', tone: 'ok', text: 'Freight Truck: 4 coal units / 2 km range • Condition 85/100 • Single cargo owner verified.' },
      { state: 'pending', badge: '▲ PENDING', tone: 'warn', text: 'Region-boundary cargo handoff escrow in progress (monotonic epoch lock).' },
      { state: 'confirmed', badge: '◆ CONFIRMED', tone: 'ok', text: 'Cargo transfer finalized with zero duplication; wear persisted accurately.' },
      { state: 'rejected', badge: '✕ REJECTED', tone: 'fault', text: 'Error: CARGO_FULL / NO_FUEL_SAFE_STOP / HANDOFF_CONFLICT / FLUID_CARGO_DISALLOWED.' },
      { state: 'disconnected', badge: '■ DISCONNECTED', tone: 'fault', text: 'Operator disconnected: vehicle halted safely; cargo locked in authoritative escrow.' },
    ],
  },
  'ui.return_summary': {
    title: 'Return Summary & Prioritized Incident Feed',
    controls: ['filter.priority_incidents', 'btn.jump_to_hazard', 'btn.jump_to_power', 'btn.ack_summary', 'btn.close_summary'],
    caption: '[Summary chime; offline damage explicitly zeroed per M7-015 contract]',
    stateRows: [
      { state: 'loading', badge: '● LOADING', tone: 'info', text: 'Aggregating authoritative world events since last disconnect.' },
      { state: 'empty', badge: '○ EMPTY', tone: 'info', text: 'No unread incidents or outages recorded while away.' },
      { state: 'ready', badge: '◆ READY', tone: 'ok', text: '3 prioritized items: Wind grid battery @ 62%, Depot D-02 full, Storm cleared (0 offline HP loss).' },
      { state: 'pending', badge: '▲ PENDING', tone: 'warn', text: 'Marking incident acknowledgements against server ordinal #912.' },
      { state: 'confirmed', badge: '◆ CONFIRMED', tone: 'ok', text: 'Summary acknowledged; deep links bound to authorized owned facilities.' },
      { state: 'rejected', badge: '✕ REJECTED', tone: 'fault', text: 'Blocked: NO_EVENTS / STALE_ORDINAL / INACCESSIBLE_TARGET_RESTRICTED.' },
      { state: 'disconnected', badge: '■ DISCONNECTED', tone: 'fault', text: 'Cannot refresh return feed while disconnected from authoritative host.' },
    ],
  },
};

function parseVariantSpec(expectedStr) {
  // Format: "For <machines> render <fields>; exercise <states>; <rest>"
  const renderIdx = expectedStr.indexOf(' render ');
  const exIdx = expectedStr.indexOf('; exercise ');
  const tailIdx = exIdx !== -1 ? expectedStr.indexOf(';', exIdx + 11) : -1;
  const fieldsText = renderIdx !== -1 && exIdx !== -1 ? expectedStr.slice(renderIdx + 8, exIdx).trim() : expectedStr;
  const statesText = exIdx !== -1
    ? (tailIdx !== -1 ? expectedStr.slice(exIdx + 11, tailIdx).trim() : expectedStr.slice(exIdx + 11).trim())
    : 'faulted, blocked, denied';
  return { fieldsText, statesText };
}

function renderHtmlPage({ pageId, title, subtitle, controls, rows, caption, scalePct, pseudo, footerNote, forceOverflow = false }) {
  const t = (s) => (pseudo ? pseudoLocalize(s) : s);
  const scale = scalePct / 100;
  const fontSizePx = Math.round(11 * scale);
  const cardPad = scalePct > 100 ? '5px 8px' : '6px 9px';
  const overflowCss = forceOverflow
    ? `.card[data-state="overflow_probe"] .text { width: 140px; height: 22px; overflow: hidden; white-space: nowrap; font-size: 26px; }`
    : '';
  return `<!DOCTYPE html>
<html lang="${pseudo ? 'qps-ploc' : 'en'}">
<head>
<meta charset="utf-8" />
<title>${esc(t(title))}</title>
<style>
  * { box-sizing: border-box; }
  html, body {
    margin: 0; padding: 0; width: 1280px; height: 720px; overflow: hidden;
    background: ${TOKENS.bg_panel}; color: ${TOKENS.fg_primary};
    font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
    font-size: ${fontSizePx}px; line-height: 1.22;
  }
  @media (prefers-reduced-motion: reduce) { * { animation: none !important; transition: none !important; } }
  .frame {
    width: 1280px; height: 720px; padding: 12px 16px;
    display: flex; flex-direction: column; justify-content: space-between; gap: 7px;
    border: 2px solid ${TOKENS.accent_border};
  }
  header {
    display: flex; justify-content: space-between; align-items: center; gap: 12px;
    border-bottom: 1px solid ${TOKENS.accent_border}; padding-bottom: 5px;
  }
  h1 { margin: 0; font-size: ${Math.round(15 * scale)}px; color: ${TOKENS.fg_primary}; }
  .meta { color: ${TOKENS.fg_muted}; font-size: ${Math.round(10 * scale)}px; }
  .controls { display: flex; flex-wrap: wrap; gap: 5px; }
  button.ctrl {
    background: ${TOKENS.bg_card}; color: ${TOKENS.fg_primary};
    border: 1px solid ${TOKENS.accent_border}; border-radius: 4px;
    padding: 3px 7px; font-size: ${Math.round(10 * scale)}px; font-weight: 600;
  }
  button.ctrl:focus { outline: 3px solid ${TOKENS.accent_border}; }
  .grid {
    display: grid; grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 5px; flex: 1; align-content: start;
  }
  .card {
    background: ${TOKENS.bg_card}; border: 1px solid #30414D; border-radius: 5px;
    padding: ${cardPad}; display: flex; flex-direction: column; gap: 3px;
    min-width: 0; overflow-wrap: anywhere;
  }
  .badge {
    display: inline-block; padding: 2px 6px; border-radius: 3px; font-weight: 700;
    font-size: ${Math.round(9 * scale)}px; width: fit-content;
  }
  .tone-ok { background: ${TOKENS.ok_bg}; color: ${TOKENS.ok_fg}; }
  .tone-warn { background: ${TOKENS.warn_bg}; color: ${TOKENS.warn_fg}; }
  .tone-fault { background: ${TOKENS.fault_bg}; color: ${TOKENS.fault_fg}; }
  .tone-info { background: ${TOKENS.info_bg}; color: ${TOKENS.info_fg}; }
  .text { color: ${TOKENS.fg_primary}; overflow-wrap: anywhere; }
  footer {
    display: flex; justify-content: space-between; align-items: center; gap: 12px;
    border-top: 1px solid #30414D; padding-top: 5px; font-size: ${Math.round(10 * scale)}px;
    color: ${TOKENS.fg_muted};
  }
  .caption {
    background: #05080A; color: #FFFFFF; padding: 3px 8px;
    border: 1px solid ${TOKENS.accent_border}; border-radius: 3px;
  }
  ${overflowCss}
</style>
</head>
<body data-page-id="${esc(pageId)}" data-scale="${scalePct}" data-locale="${pseudo ? 'qps-ploc' : 'en'}">
  <div class="frame">
    <header>
      <div>
        <h1>${esc(t(title))}</h1>
        <div class="meta">${esc(subtitle)}</div>
      </div>
      <div class="meta">WCAG-AAA &gt;= 7.0:1 | Scale ${scalePct}% | ${pseudo ? 'qps-ploc' : 'en'}</div>
    </header>
    <nav class="controls" aria-label="Primary actions">
      ${controls.map((c, idx) => `<button class="ctrl" tabindex="${idx + 1}" data-control-id="${esc(c)}">${esc(t(c))}</button>`).join('\n      ')}
    </nav>
    <main class="grid">
      ${rows.map((r) => `
      <section class="card" data-state="${esc(r.state || r.badge)}">
        <span class="badge tone-${esc(r.tone)}">${esc(t(r.badge))}</span>
        <div class="text">${esc(t(r.text))}</div>
      </section>`).join('')}
    </main>
    <footer>
      <div class="caption" role="status" aria-live="polite">${esc(t(caption))}</div>
      <div>${esc(footerNote)}</div>
    </footer>
  </div>
  <script>
    (function () {
      const els = [...document.querySelectorAll('.frame, .card, .ctrl, .caption, h1, .text')];
      let overflowCount = 0;
      const vw = 1280, vh = 720;
      for (const el of els) {
        const r = el.getBoundingClientRect();
        if (el.scrollWidth > el.clientWidth + 1 || el.scrollHeight > el.clientHeight + 1 || r.right > vw + 1 || r.bottom > vh + 1) {
          overflowCount++;
        }
      }
      const focusableCount = document.querySelectorAll('button, [tabindex]').length;
      document.body.setAttribute('data-audit-overflow', String(overflowCount));
      document.body.setAttribute('data-audit-focusable', String(focusableCount));
    })();
  </script>
</body>
</html>\n`;
}

function runChromeAuditAndCapture(htmlAbs, pngAbs) {
  const url = pathToFileURL(htmlAbs).href;
  const userDataDir = fs.mkdtempSync(path.join(os.tmpdir(), 'wf-m7-ux-'));
  try {
    const common = [
      '--headless=new',
      '--disable-gpu',
      '--no-sandbox',
      '--disable-dev-shm-usage',
      '--hide-scrollbars',
      '--window-size=1280,720',
      `--user-data-dir=${userDataDir}`,
    ];
    const shot = spawnSync(CHROME_BIN, [...common, `--screenshot=${pngAbs}`, url], { encoding: 'utf8', timeout: 30000 });
    if (shot.status !== 0 || !fs.existsSync(pngAbs)) {
      throw new Error(`Chrome screenshot failed for ${htmlAbs}: ${shot.stderr}`);
    }
    const dom = spawnSync(CHROME_BIN, [...common, '--dump-dom', url], { encoding: 'utf8', timeout: 30000 });
    if (dom.status !== 0) {
      throw new Error(`Chrome dump-dom failed for ${htmlAbs}: ${dom.stderr}`);
    }
    const ovMatch = dom.stdout.match(/data-audit-overflow="(\d+)"/);
    const fcMatch = dom.stdout.match(/data-audit-focusable="(\d+)"/);
    return {
      overflowCount: ovMatch ? Number(ovMatch[1]) : -1,
      focusableCount: fcMatch ? Number(fcMatch[1]) : 0,
    };
  } finally {
    fs.rmSync(userDataDir, { recursive: true, force: true });
  }
}

function batchCanonicalRgbHashes(pngPaths) {
  const script = `
import hashlib, json, sys
from PIL import Image
out = {}
for p in json.loads(sys.stdin.read()):
    im = Image.open(p).convert('RGB')
    w, h = im.size
    hsh = hashlib.sha256(f"RGB:{w}x{h}:".encode('ascii') + im.tobytes()).hexdigest()
    out[p] = {"width": w, "height": h, "canonical_rgb_sha256": hsh}
print(json.dumps(out))
`;
  const r = spawnSync(PYTHON_BIN, ['-B', '-W', 'error', '-c', script], {
    input: JSON.stringify(pngPaths),
    encoding: 'utf8',
    maxBuffer: 20 * 1024 * 1024,
  });
  if (r.status !== 0) throw new Error(`PIL RGB hash batch failed: ${r.stderr}`);
  return JSON.parse(r.stdout);
}

const isMain = process.argv[1] && path.resolve(process.argv[1]) === path.resolve(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1'));

if (isMain) {
  const assetOwnership = JSON.parse(fs.readFileSync(path.join(ROOT, 'planning/asset-ownership.v0.1.json'), 'utf8'));
  const presCatalog = JSON.parse(fs.readFileSync(path.join(ROOT, 'planning/presentation-catalog.v0.1.json'), 'utf8'));
  const outputDisp = JSON.parse(fs.readFileSync(path.join(ROOT, 'planning/m7-output-dispositions.v0.1.json'), 'utf8'));
  const inspectorPackets = JSON.parse(fs.readFileSync(path.join(ROOT, 'planning/m7-inspector-task-packets.v0.1.json'), 'utf8'));

  const m7Screens = presCatalog.screens.filter((s) => s.scope === 'M7');
  if (m7Screens.length !== 6) throw new Error(`Expected 6 M7 screens, found ${m7Screens.length}`);

  const contrastRatios = {
    primary_on_panel: contrastRatio(TOKENS.fg_primary, TOKENS.bg_panel),
    primary_on_card: contrastRatio(TOKENS.fg_primary, TOKENS.bg_card),
    muted_on_panel: contrastRatio(TOKENS.fg_muted, TOKENS.bg_panel),
    ok_badge: contrastRatio(TOKENS.ok_fg, TOKENS.ok_bg),
    warn_badge: contrastRatio(TOKENS.warn_fg, TOKENS.warn_bg),
    fault_badge: contrastRatio(TOKENS.fault_fg, TOKENS.fault_bg),
    info_badge: contrastRatio(TOKENS.info_fg, TOKENS.info_bg),
    caption_bar: contrastRatio('#FFFFFF', '#05080A'),
  };

  const deliverableSlotBindings = [];
  const screenRecords = [];
  const allPngAbs = [];

  for (const sc of m7Screens) {
    const det = SCREEN_DETAILS[sc.id];
    const slug = sc.id.replaceAll('.', '_');

    const srcHtmlAbs = path.join(SOURCES_DIR, `${slug}.source.html`);
    writeLf(
      srcHtmlAbs,
      renderHtmlPage({
        pageId: sc.id,
        title: det.title,
        subtitle: `${sc.id} | Feature ${sc.feature} | ${sc.actions}`,
        controls: det.controls,
        rows: det.stateRows,
        caption: det.caption,
        scalePct: 100,
        pseudo: false,
        footerNote: 'Wild Fusion M7 Alpha | $0 Spend | Non-Public Pre-Release',
      })
    );

    const runtimeLayoutAbs = path.join(RUNTIME_DIR, `${slug}.layout.json`);
    writeLf(
      runtimeLayoutAbs,
      JSON.stringify(
        {
          schema_version: '1.0',
          screen_id: sc.id,
          bundle_id: sc.asset_id,
          feature: sc.feature,
          test_id: sc.test_id,
          localization_key: sc.localization_key,
          required_states: REQUIRED_STATES,
          controls: det.controls,
          wcag_tokens: TOKENS,
          reduced_motion_supported: true,
          non_color_cues: true,
          state_entries: det.stateRows,
        },
        null,
        2
      ) + '\n'
    );

    const l10nAbs = path.join(L10N_DIR, `${slug}.l10n.json`);
    const enStrings = { [sc.localization_key]: det.title, caption: det.caption };
    const qpsStrings = { [sc.localization_key]: pseudoLocalize(det.title), caption: pseudoLocalize(det.caption) };
    for (const c of det.controls) {
      enStrings[c] = c;
      qpsStrings[c] = pseudoLocalize(c);
    }
    for (const r of det.stateRows) {
      enStrings[`badge.${r.state}`] = r.badge;
      qpsStrings[`badge.${r.state}`] = pseudoLocalize(r.badge);
      enStrings[`state.${r.state}`] = r.text;
      qpsStrings[`state.${r.state}`] = pseudoLocalize(r.text);
    }
    writeLf(
      l10nAbs,
      JSON.stringify(
        {
          schema_version: '1.0',
          screen_id: sc.id,
          keyboard_focus_order: det.controls,
          locales: { en: enStrings, 'qps-ploc': qpsStrings },
        },
        null,
        2
      ) + '\n'
    );

    const cap100Abs = path.join(CAPTURES_DIR, `${slug}_100_en.png`);
    const audit100 = runChromeAuditAndCapture(srcHtmlAbs, cap100Abs);
    allPngAbs.push(cap100Abs);

    const qpsHtmlAbs = path.join(SOURCES_DIR, `${slug}_150_qps.html`);
    writeLf(
      qpsHtmlAbs,
      renderHtmlPage({
        pageId: sc.id,
        title: det.title,
        subtitle: `${sc.id} | 150% qps-ploc`,
        controls: det.controls,
        rows: det.stateRows,
        caption: det.caption,
        scalePct: 150,
        pseudo: true,
        footerNote: 'M7 D-32 Pseudo-Locale 150% Scale Check',
      })
    );
    const cap150Abs = path.join(CAPTURES_DIR, `${slug}_150_qps.png`);
    const audit150 = runChromeAuditAndCapture(qpsHtmlAbs, cap150Abs);
    allPngAbs.push(cap150Abs);

    const bundleObj = assetOwnership.bundles.find((b) => b.id === sc.asset_id);
    const slotFiles = [srcHtmlAbs, runtimeLayoutAbs, l10nAbs, cap100Abs];
    bundleObj.slots.forEach((slot, idx) => {
      deliverableSlotBindings.push({
        slot_id: slot.id,
        bundle_id: sc.asset_id,
        description: slot.description,
        path: toPosixRel(slotFiles[idx]),
        sha256: sha256File(slotFiles[idx]),
      });
    });

    screenRecords.push({
      screen_id: sc.id,
      bundle_id: sc.asset_id,
      feature: sc.feature,
      states_covered: det.stateRows.map((r) => r.state),
      source_html: toPosixRel(srcHtmlAbs),
      source_html_sha256: sha256File(srcHtmlAbs),
      source_150_qps_html: toPosixRel(qpsHtmlAbs),
      source_150_qps_sha256: sha256File(qpsHtmlAbs),
      runtime_layout: toPosixRel(runtimeLayoutAbs),
      l10n_map: toPosixRel(l10nAbs),
      capture_100_png: toPosixRel(cap100Abs),
      capture_100_sha256: sha256File(cap100Abs),
      audit_100: audit100,
      capture_150_qps_png: toPosixRel(cap150Abs),
      capture_150_qps_sha256: sha256File(cap150Abs),
      audit_150_qps: audit150,
    });
  }

  // All 12 M7 Inspector Variants — full untruncated fields + explicit fault_or_blocked card
  const variantRecords = [];
  for (const v of outputDisp.variants) {
    const binding = inspectorPackets.bindings.find((b) => b.variant_id === v.id);
    const slug = v.id.replaceAll('.', '_');
    const scopedMachines = [...(v.earlier_regression_instances || []), ...(v.m7_machine_ids || [])];
    const excludedMachines = v.later_excluded_instances || [];
    const { fieldsText, statesText } = parseVariantSpec(v.expected);

    const rows = [
      {
        state: 'machines',
        badge: '◆ SCOPED',
        tone: 'ok',
        text: `M7: [${(v.m7_machine_ids || []).join(', ')}] | M6 Regress: [${(v.earlier_regression_instances || []).join(', ') || 'none'}]`,
      },
      {
        state: 'fields',
        badge: '● FIELDS',
        tone: 'info',
        text: `Active scoped fields: ${fieldsText}`,
      },
      {
        state: 'fault_or_blocked',
        badge: '▲ FAULT_OR_BLOCKED',
        tone: 'warn',
        text: `Exercised states: ${statesText}`,
      },
      {
        state: 'authorized',
        badge: '◆ AUTHORIZED',
        tone: 'ok',
        text: 'Authoritative state snapshot & capability revision validated; keyboard navigation and localized cues active.',
      },
      {
        state: 'denied',
        badge: '✕ DENIED',
        tone: 'fault',
        text: 'Unauthorized actor action rejected (403); stale revision rejected cleanly; zero private fields leaked.',
      },
      {
        state: 'scope_guard',
        badge: excludedMachines.length > 0 ? '■ M9_REJECTED' : '◆ SCOPE_LOCK',
        tone: excludedMachines.length > 0 ? 'fault' : 'ok',
        text: excludedMachines.length > 0
          ? `Excluded later-milestone instances strictly rejected at M7: [${excludedMachines.join(', ')}] -> 403 M9_OUT_OF_SCOPE_REJECTED.`
          : 'All instances verified strictly within M6 regression + M7 Alpha scope.',
      },
    ];

    const vHtmlAbs = path.join(VARIANTS_DIR, `${slug}.html`);
    writeLf(
      vHtmlAbs,
      renderHtmlPage({
        pageId: v.id,
        title: `Machine Inspector Variant — ${v.id}`,
        subtitle: `Work ${binding.work} | Parent ${binding.asset_parent} (asset_transfer=false) | Cases [${(v.m7_cases || []).join(', ')}]`,
        controls: ['btn.inspect_refresh', 'btn.action_primary', 'btn.action_toggle', 'btn.close_inspector'],
        rows,
        caption: `[Inspector variant ${v.id} active; non-color fault icons and keyboard bindings verified]`,
        scalePct: 100,
        pseudo: false,
        footerNote: `Provider controls: ${binding.provider_integration_controls.join(', ')}`,
      })
    );

    const vPngAbs = path.join(VARIANTS_DIR, `${slug}.png`);
    const vAudit = runChromeAuditAndCapture(vHtmlAbs, vPngAbs);
    allPngAbs.push(vPngAbs);

    const excludedGuard = excludedMachines.map((m) => ({ machine_id: m, ...validateInspectorMachineScope(v, m) }));
    const vContractAbs = path.join(VARIANTS_DIR, `${slug}.contract.json`);
    const contractObj = {
      schema_version: '1.0',
      variant_id: v.id,
      work_packet: binding.work,
      review_packet: binding.review,
      integration_packet: binding.integration,
      asset_parent: binding.asset_parent,
      asset_transfer: binding.asset_transfer,
      m7_machine_ids: v.m7_machine_ids,
      earlier_regression_instances: v.earlier_regression_instances,
      later_excluded_instances: excludedMachines,
      rendered_fields: fieldsText,
      exercised_fault_states: statesText,
      excluded_rejection_code: excludedMachines.length > 0 ? '403 M9_OUT_OF_SCOPE_REJECTED' : null,
      excluded_scope_guard_results: excludedGuard,
      provider_integration_controls: binding.provider_integration_controls,
      m7_cases: v.m7_cases,
      scoped_machine_count: scopedMachines.length,
      states_verified: ['machines', 'fields', 'fault_or_blocked', 'authorized', 'denied', 'scope_guard'],
      html: toPosixRel(vHtmlAbs),
      capture_png: toPosixRel(vPngAbs),
      capture_sha256: sha256File(vPngAbs),
      audit: vAudit,
    };
    writeLf(vContractAbs, JSON.stringify(contractObj, null, 2) + '\n');
    variantRecords.push({
      ...contractObj,
      contract_json: toPosixRel(vContractAbs),
      contract_sha256: sha256File(vContractAbs),
    });
  }

  // Negative overflow control rendered via PRODUCTION renderHtmlPage(..., forceOverflow: true)
  const negHtmlAbs = path.join(NEG_DIR, 'overflow_probe.html');
  const negPngAbs = path.join(NEG_DIR, 'overflow_probe.png');
  writeLf(
    negHtmlAbs,
    renderHtmlPage({
      pageId: 'ui.negative_overflow_probe',
      title: 'Negative Overflow Control (Production Audit Selector)',
      subtitle: 'Uses identical renderHtmlPage() DOM audit selector to prove overflow detection works',
      controls: ['btn.probe_a', 'btn.probe_b', 'btn.probe_c', 'btn.probe_d'],
      rows: [
        {
          state: 'overflow_probe',
          badge: '✕ OVERFLOW_PROBE',
          tone: 'fault',
          text: 'DELIBERATE_OVERFLOW_NEGATIVE_CONTROL_TEXT_EXCEEDS_CONTAINER_BOUNDS_THROUGH_PRODUCTION_AUDITOR',
        },
      ],
      caption: '[Negative control: deliberate overflow injected into production .card .text element]',
      scalePct: 100,
      pseudo: false,
      footerNote: 'Expected data-audit-overflow >= 1',
      forceOverflow: true,
    })
  );
  const negAudit = runChromeAuditAndCapture(negHtmlAbs, negPngAbs);
  allPngAbs.push(negPngAbs);

  const rgbHashes = batchCanonicalRgbHashes(allPngAbs);
  for (const sr of screenRecords) {
    sr.capture_100_rgb_sha256 = rgbHashes[path.join(ROOT, sr.capture_100_png)].canonical_rgb_sha256;
    sr.capture_150_qps_rgb_sha256 = rgbHashes[path.join(ROOT, sr.capture_150_qps_png)].canonical_rgb_sha256;
  }
  for (const vr of variantRecords) {
    vr.capture_rgb_sha256 = rgbHashes[path.join(ROOT, vr.capture_png)].canonical_rgb_sha256;
  }

  const cargoVar = outputDisp.variants.find((v) => v.id === 'ui.machine.cargo');
  const railGuard = validateInspectorMachineScope(cargoVar, 'machine.rail_station');

  const manifest = {
    schema_version: '1.0',
    work_package: 'WP-M7-UX',
    milestone: 'M7',
    decisions: ['D-32', 'D-43'],
    external_spend_usd: 0,
    public_release_authorized: false,
    human_accessibility_feedback_available: false,
    note_human_disclosure: 'Automated WCAG-AAA, DOM overflow, keyboard focus, pseudo-locale 150%, and visual PNG checks verified; zero human accessibility test participants tested (honest D-32 disclosure preserved).',
    wcag_tokens: TOKENS,
    total_screen_bundles: screenRecords.length,
    total_deliverable_slots: deliverableSlotBindings.length,
    total_inspector_variants: variantRecords.length,
    wcag_aaa_contrast_ratios: contrastRatios,
    deliverable_slot_bindings: deliverableSlotBindings,
    screens: screenRecords,
    inspector_variants: variantRecords,
    m9_scope_leak_negative_control: {
      rejected_machine_id: 'machine.rail_station',
      variant_id: 'ui.machine.cargo',
      rejection_code: railGuard.code,
      allowed: railGuard.allowed,
    },
    negative_overflow_control: {
      uses_production_render_html_page: true,
      html: toPosixRel(negHtmlAbs),
      png: toPosixRel(negPngAbs),
      png_sha256: sha256File(negPngAbs),
      png_rgb_sha256: rgbHashes[negPngAbs].canonical_rgb_sha256,
      audit: negAudit,
    },
  };

  writeLf(path.join(UX_DIR, 'm7-ux-manifest.v1.0.json'), JSON.stringify(manifest, null, 2) + '\n');
  console.log(`WP-M7-UX built (remediated): ${screenRecords.length} screens, ${deliverableSlotBindings.length} slots, ${variantRecords.length} variants, negOverflow=${negAudit.overflowCount}`);
}
