#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M1 (WP-104/OUT-03) Evidence Schema & Lifecycle Adapter
 * Separates lifecycle states, enforces distinct persisted independent reviewers, validates live
 * artifact SHA-256 digests and Git execution-head ancestry (`git merge-base --is-ancestor`),
 * blocks missing/skipped mandatory cases, and prevents promoting `schema_valid_fixture_only`
 * fixtures to `passed_in_runtime`.
 */
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const ROOT = process.cwd();

export const ALLOWED_LIFECYCLE_STATES = new Set([
  'self_tested_candidate',
  'independently_reviewed',
  'accepted',
  'schema_valid_fixture_only',
  'blocked_pa03_workstation_gpu',
  'passed_in_runtime',
]);

function sha256Abs(abs) {
  return createHash('sha256').update(fs.readFileSync(abs)).digest('hex');
}

function sha256Text(text) {
  return createHash('sha256').update(text, 'utf8').digest('hex');
}

function readJsonIf(abs) {
  return fs.existsSync(abs) ? JSON.parse(fs.readFileSync(abs, 'utf8')) : null;
}

function isGitAncestor(ancestorSha, descendantRef, root) {
  if (!/^[0-9a-f]{40}$/i.test(String(ancestorSha || ''))) {
    return false;
  }
  const res = spawnSync('git', ['merge-base', '--is-ancestor', ancestorSha, descendantRef], {
    cwd: root,
    encoding: 'utf8',
    timeout: 15000,
  });
  return res.status === 0;
}

export function validateEnvelope(envelope, { root = ROOT } = {}) {
  if (!envelope || typeof envelope !== 'object') {
    throw new Error('invalid_envelope_object');
  }
  if (envelope.evidence_level === 'schema_valid_fixture_only') {
    if (
      envelope.runtime_promotion_allowed === true ||
      envelope.verdict === 'passed_in_runtime' ||
      envelope.status === 'passed_in_runtime'
    ) {
      throw new Error('illegal_schema_valid_as_runtime_pass');
    }
  }
  if (!envelope.stdout_raw || typeof envelope.log_sha256 !== 'string' || envelope.log_sha256.length !== 64) {
    throw new Error('missing_or_corrupt_capture_log');
  }
  const recomputedLog = sha256Text(`${envelope.stdout_raw}\n---stderr---\n${envelope.stderr_raw || ''}\n`);
  if (recomputedLog !== envelope.log_sha256) {
    throw new Error('envelope_log_sha256_mismatch');
  }
  const fp = envelope.host_env_fingerprint;
  if (!fp || fp.display_stripped !== true || fp.gpu_required !== false) {
    throw new Error('undeclared_or_display_leaked_env');
  }
  for (const [rel, expectedSha] of Object.entries(envelope.input_hashes || {})) {
    const abs = path.join(root, rel);
    if (!fs.existsSync(abs) || sha256Abs(abs) !== expectedSha) {
      throw new Error(`modified_artifact_hash_mismatch:${rel}`);
    }
  }
  return {
    scenario_id: envelope.scenario_id,
    evidence_level: envelope.evidence_level,
    runtime_promotion_allowed: envelope.runtime_promotion_allowed,
    envelope_sha256: envelope.envelope_sha256,
  };
}

export function validateSliceReceipt(
  receipt,
  {
    root = ROOT,
    expectedMandatoryCases = [],
    reviewReceiptOverride = undefined,
    headSha = 'HEAD',
    remoteSha = 'origin/main',
    branch = 'main',
    checkRemoteAncestry = true,
  } = {},
) {
  if (!receipt || typeof receipt !== 'object') {
    throw new Error('invalid_slice_receipt');
  }
  if (!ALLOWED_LIFECYCLE_STATES.has(receipt.status)) {
    throw new Error(`invalid_lifecycle_state:${receipt.status}`);
  }

  // 1. Prevent schema-valid fixture promotion to runtime pass
  const fixtureLevel = receipt.evidence_level || receipt.dual_envelope_capture?.evidence_level || null;
  if (fixtureLevel === 'schema_valid_fixture_only') {
    if (
      receipt.status === 'passed_in_runtime' ||
      receipt.verdict === 'passed_in_runtime' ||
      receipt.runtime_promotion_allowed === true ||
      receipt.dual_envelope_capture?.runtime_promotion_allowed === true
    ) {
      throw new Error('illegal_schema_valid_as_runtime_pass');
    }
  }

  // 2. Branch & Git execution-head ancestry check
  if (branch !== 'main') {
    throw new Error(`incompatible_execution_head:branch=${branch}`);
  }
  if (!receipt.execution_baseline || !isGitAncestor(receipt.execution_baseline, headSha, root)) {
    throw new Error(`incompatible_execution_head:head_not_descendant:${receipt.execution_baseline}`);
  }
  if (checkRemoteAncestry && !isGitAncestor(receipt.execution_baseline, remoteSha, root)) {
    throw new Error(`incompatible_execution_head:remote_not_descendant:${receipt.execution_baseline}`);
  }

  // 3. Modified artifact check on all declared input_hashes
  const inputHashes = receipt.command_binding_protocol?.input_hashes || {};
  for (const [rel, expectedSha] of Object.entries(inputHashes)) {
    const abs = path.join(root, rel);
    if (!fs.existsSync(abs)) {
      throw new Error(`modified_artifact_missing:${rel}`);
    }
    const actualSha = sha256Abs(abs);
    if (actualSha !== expectedSha) {
      throw new Error(`modified_artifact_hash_mismatch:${rel}`);
    }
  }

  // 4. Reviewer separation + persisted review record check
  const claimedReviewed =
    receipt.status === 'independently_reviewed' ||
    receipt.independent_review?.verdict === 'independently_reviewed';
  let verifiedReviewer = null;
  if (claimedReviewed) {
    const revId = receipt.independent_review?.reviewer_conversation_id;
    if (!revId || typeof revId !== 'string') {
      throw new Error('self_review_or_missing_reviewer:missing_reviewer_id');
    }
    if (revId === receipt.work_id) {
      throw new Error('self_review_or_missing_reviewer:actor_equals_reviewer');
    }
    const reviewDirRel = receipt.review_write_set?.[0];
    if (!reviewDirRel) {
      throw new Error('missing_persisted_review_record:no_review_write_set');
    }
    const reviewReceipt =
      reviewReceiptOverride !== undefined
        ? reviewReceiptOverride
        : readJsonIf(path.join(root, reviewDirRel, 'review-receipt.v1.0.json'));
    if (!reviewReceipt) {
      throw new Error('missing_persisted_review_record');
    }
    if (reviewReceipt.verdict !== 'independently_reviewed') {
      throw new Error(`invalid_persisted_review_verdict:${reviewReceipt.verdict}`);
    }
    if (reviewReceipt.reviewer_conversation_id !== revId) {
      throw new Error(`review_receipt_reviewer_mismatch:${reviewReceipt.reviewer_conversation_id}!=${revId}`);
    }
    if (!reviewReceipt.raw_verifier_output_file || !fs.existsSync(path.join(root, reviewReceipt.raw_verifier_output_file))) {
      throw new Error(`missing_raw_verifier_output_file:${reviewReceipt.raw_verifier_output_file}`);
    }
    verifiedReviewer = revId;
  }

  // 5. Mandatory case completeness check
  const observedCases = new Map();
  if (receipt.case_execution?.id) {
    observedCases.set(receipt.case_execution.id, receipt.case_execution.verdict);
  }
  for (const c of receipt.required_local_cases || []) {
    if (c.id) observedCases.set(c.id, c.verdict);
  }
  for (const mc of expectedMandatoryCases) {
    const verdict = observedCases.get(mc);
    if (!verdict || verdict === 'skipped' || verdict !== 'PASS') {
      throw new Error(`missing_mandatory_case:${mc}:verdict=${verdict || 'missing'}`);
    }
  }

  return {
    work_package: receipt.work_package,
    slice_id: receipt.slice_id,
    status: receipt.status,
    verified_reviewer: verifiedReviewer,
    input_hashes_checked: Object.keys(inputHashes).length,
    mandatory_cases_verified: expectedMandatoryCases,
  };
}

function main() {
  const targetRel = process.argv[2];
  if (!targetRel) {
    console.error('Usage: node prototypes/test-harness/evidence-schema-adapter.mjs <receipt_rel_path>');
    process.exit(2);
  }
  const abs = path.isAbsolute(targetRel) ? targetRel : path.join(ROOT, targetRel);
  const receipt = JSON.parse(fs.readFileSync(abs, 'utf8'));
  const summary = validateSliceReceipt(receipt, { root: ROOT });
  console.log(JSON.stringify({ tool: 'evidence-schema-adapter.mjs', status: 'SCHEMA_VALID', summary }, null, 2));
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
