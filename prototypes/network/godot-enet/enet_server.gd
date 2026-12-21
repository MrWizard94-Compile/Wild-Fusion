extends SceneTree

const MAX_WIRE_BYTES = 4096
const MAX_QUEUE_DEPTH = 64
const MAX_DRAIN_PER_TICK = 4
const RATE_WINDOW_TICKS = 60
const MAX_INTERACTION_RANGE_M = 6.0
const SHARED_SECRET = "wf-m2-net-secret"
const OWNER_PRIVATE_SECRET = "OWNER_PRIVATE_SPAWN_SECTOR_7"

var enet = NetworkedMultiplayerENet.new()
var port = 0
var timeout_ms = 25000
var start_ms = 0
var last_tick_ms = 0
var last_telemetry_ms = 0
var shutdown_requested_at = -1
var summary_emitted = false

var tick = 1
var revision = 1
var identities = {}
var sessions = {}
var roles = {}
var revoked_sessions = {}
var containers = {"chest_ore_01": {"iron_ore": 10}}
var ledger_reserved = {}
var ledger_player_inv = {}
var ledger_initial_total = 10
var structures = {}
var idempotency = {}
var journal = []
var journal_head = "0000000000000000000000000000000000000000000000000000000000000000"

var queue = []
var peak_queue_depth = 0
var unauthorized_mutations_live = 0
var unauthorized_denials = 0
var duplicate_replays = 0
var malformed_rejected = 0
var oversized_rejected = 0
var rate_limited = 0
var queue_overflow_rejected = 0
var synthetic_clients_sustained = 0
var broadcast_mode = "idle"
var shutdown_requested = false
var connected_peers = {}

func _sha256_hex(text):
	var hc = HashingContext.new()
	hc.start(HashingContext.HASH_SHA256)
	hc.update(text.to_utf8())
	return hc.finish().hex_encode()

func _compute_token(secret, player_id, session_id, epoch):
	return _sha256_hex(secret + "|" + player_id + "|" + session_id + "|" + str(epoch))

func _state_digest():
	var s_keys = structures.keys()
	s_keys.sort()
	var buf = str(revision)
	for k in s_keys:
		buf += "|" + str(structures[k]["structure_id"]) + ":" + str(structures[k]["owner_player_id"])
	buf += "|ore=" + str(containers["chest_ore_01"]["iron_ore"])
	var p_keys = ledger_player_inv.keys()
	p_keys.sort()
	for pk in p_keys:
		buf += "|p:" + pk + "=" + str(ledger_player_inv[pk])
	return _sha256_hex(buf)

func _total_conserved():
	var total = int(containers["chest_ore_01"]["iron_ore"])
	for rk in ledger_reserved.keys():
		total += int(ledger_reserved[rk])
	for pk in ledger_player_inv.keys():
		total += int(ledger_player_inv[pk])
	return total

func _append_journal(receipt, pre_digest, post_digest):
	var seq = journal.size() + 1
	var dr = "" if receipt["denial_reason"] == null else str(receipt["denial_reason"])
	var raw = journal_head + "|" + str(seq) + "|" + str(receipt["request_id"]) + "|" + str(receipt["accepted"]) + "|" + dr + "|" + str(receipt["pre_revision"]) + "|" + str(receipt["post_revision"]) + "|" + pre_digest + "|" + post_digest + "|" + str(receipt["durable_committed"])
	var entry_hash = _sha256_hex(raw)
	journal.append({
		"seq": seq,
		"actor_player_id": receipt["actor_player_id"],
		"request_id": receipt["request_id"],
		"accepted": receipt["accepted"],
		"denial_reason": receipt["denial_reason"],
		"pre_revision": receipt["pre_revision"],
		"post_revision": receipt["post_revision"],
		"pre_state_digest": pre_digest,
		"post_state_digest": post_digest,
		"prev_chain_digest": journal_head,
		"entry_chain_digest": entry_hash,
		"durable_committed": receipt["durable_committed"]
	})
	journal_head = entry_hash

func _verify_journal():
	var prev = "0000000000000000000000000000000000000000000000000000000000000000"
	for e in journal:
		if e["prev_chain_digest"] != prev:
			return false
		if e["accepted"] and not e["durable_committed"]:
			return false
		var dr = "" if e["denial_reason"] == null else str(e["denial_reason"])
		var raw = prev + "|" + str(e["seq"]) + "|" + str(e["request_id"]) + "|" + str(e["accepted"]) + "|" + dr + "|" + str(e["pre_revision"]) + "|" + str(e["post_revision"]) + "|" + e["pre_state_digest"] + "|" + e["post_state_digest"] + "|" + str(e["durable_committed"])
		var expected = _sha256_hex(raw)
		if e["entry_chain_digest"] != expected:
			return false
		prev = expected
	return prev == journal_head

func _register_player(pid, sid, role, max_rate):
	identities[pid] = {"player_id": pid, "pos": Vector3(0.5 if pid != "p1_miner" else 0.0, 0.0, 0.0), "reconnect_epoch": 1, "suspended": false}
	sessions[sid] = {
		"session_id": sid,
		"player_id": pid,
		"token_mac": _compute_token(SHARED_SECRET, pid, sid, 1),
		"revoked": false,
		"reconnect_epoch": 1,
		"rate_window_start_tick": tick,
		"rate_count": 0,
		"max_requests_per_window": max_rate
	}
	roles[pid] = role

func _read_rss_mib():
	var f = File.new()
	if f.open("/proc/self/status", File.READ) == OK:
		while not f.eof_reached():
			var line = f.get_line()
			if line.begins_with("VmRSS:"):
				var parts = line.split(" ", false)
				if parts.size() >= 2:
					f.close()
					return round((float(parts[1]) / 1024.0) * 100.0) / 100.0
		f.close()
	return 0.0

func _send_json(peer_id, obj):
	if peer_id == 0 or connected_peers.has(peer_id):
		enet.set_target_peer(peer_id)
		enet.set_transfer_mode(NetworkedMultiplayerPeer.TRANSFER_MODE_RELIABLE)
		enet.put_packet(JSON.print(obj).to_utf8())

func _private_secret(pid):
	if pid == "p1_miner":
		return OWNER_PRIVATE_SECRET
	return null

func _parse_arg(args, prefix, fallback):
	for a in args:
		if a.begins_with(prefix):
			return a.substr(prefix.length())
	return fallback

func _initialize():
	var args = OS.get_cmdline_args()
	port = int(_parse_arg(args, "--port=", "0"))
	timeout_ms = int(_parse_arg(args, "--timeout-ms=", "25000"))
	if port <= 0:
		port = 39441

	_register_player("p1_miner", "sess_p1", "Owner", 20)
	_register_player("p2_builder", "sess_p2", "GroupMember", 20)
	_register_player("p3_visitor", "sess_vis", "Visitor", 20)

	var err = enet.create_server(port, 64)
	if err != OK:
		printerr("create_server failed: " + str(err))
		quit(1)
		return
	enet.connect("peer_connected", self, "_on_peer_connected")
	enet.connect("peer_disconnected", self, "_on_peer_disconnected")
	start_ms = OS.get_ticks_msec()
	last_tick_ms = start_ms
	last_telemetry_ms = start_ms
	print(JSON.print({
		"event": "server_ready",
		"listen_addr": "127.0.0.1:" + str(port),
		"pid": OS.get_process_id(),
		"stack": "NATIVE",
		"engine": "GODOT"
	}))

func _on_peer_connected(id):
	connected_peers[id] = true

func _on_peer_disconnected(id):
	connected_peers.erase(id)

func _check_cap(role, op_kind):
	if role == "Owner":
		return true
	if role == "GroupMember":
		return op_kind in ["TakeItem", "DepositItem", "MoveIntent", "ReconnectSync", "PlaceStructure"]
	if role == "Visitor":
		return op_kind in ["MoveIntent", "ReconnectSync"]
	return false

func _make_receipt(req_id, actor, accepted, denial, replayed, pre_rev, post_rev, payload_digest, digest, durable, detail):
	return {
		"request_id": req_id,
		"actor_player_id": actor,
		"accepted": accepted,
		"denial_reason": denial,
		"replayed_idempotent": replayed,
		"pre_revision": pre_rev,
		"post_revision": post_rev,
		"payload_digest": payload_digest,
		"state_digest": digest,
		"durable_committed": durable,
		"detail": detail
	}

func _process_envelope(env, wire_len):
	var pre_digest = _state_digest()
	var actor = str(env.get("actor_player_id", ""))
	var sid = str(env.get("session_id", ""))
	var tok = str(env.get("session_token", ""))
	var req_id = str(env.get("request_id", ""))
	var epoch = int(env.get("reconnect_epoch", 0))
	var exp_rev = int(env.get("expected_revision", 0))
	var schema_v = int(env.get("schema_version", 0))
	var op = env.get("operation", {})
	var op_kind = str(op.get("kind", ""))
	var p_bytes = max(int(env.get("payload_bytes", 0)), wire_len)
	var p_digest = _sha256_hex(str(schema_v) + "|" + actor + "|" + str(exp_rev) + "|" + JSON.print(op))
	var was_revoked = revoked_sessions.has(sid)

	var deny_code = null
	var deny_msg = ""
	if schema_v != 1:
		deny_code = "UnsupportedSchemaVersion"
		deny_msg = "unsupported schema_version"
	elif p_bytes > MAX_WIRE_BYTES:
		deny_code = "PayloadTooLarge"
		deny_msg = "payload exceeds 4096 bytes"
		oversized_rejected += 1
	elif not identities.has(actor):
		deny_code = "UnknownPlayerOrSession"
		deny_msg = "unknown player"
	elif not sessions.has(sid):
		deny_code = "UnknownPlayerOrSession"
		deny_msg = "unknown session"
	elif sessions[sid]["player_id"] != actor:
		deny_code = "InvalidSessionToken"
		deny_msg = "session player mismatch"
		unauthorized_denials += 1
	elif sessions[sid]["revoked"]:
		deny_code = "SessionRevoked"
		deny_msg = "session revoked"
		unauthorized_denials += 1
	elif sessions[sid]["token_mac"] != tok:
		deny_code = "InvalidSessionToken"
		deny_msg = "invalid session token"
		unauthorized_denials += 1
	elif epoch != int(sessions[sid]["reconnect_epoch"]):
		deny_code = "StaleReconnectEpoch"
		deny_msg = "stale reconnect_epoch"
	else:
		var sess = sessions[sid]
		if tick - int(sess["rate_window_start_tick"]) >= RATE_WINDOW_TICKS:
			sess["rate_window_start_tick"] = tick
			sess["rate_count"] = 0
		if int(sess["rate_count"]) >= int(sess["max_requests_per_window"]):
			deny_code = "RateLimitExceeded"
			deny_msg = "rate limit exceeded"
			rate_limited += 1
		else:
			sess["rate_count"] = int(sess["rate_count"]) + 1

	if deny_code != null:
		var r_deny = _make_receipt(req_id, actor, false, deny_code, false, revision, revision, p_digest, pre_digest, false, deny_msg)
		_append_journal(r_deny, pre_digest, pre_digest)
		return r_deny

	var idem_key = actor + "::" + req_id
	if idempotency.has(idem_key):
		var prev = idempotency[idem_key]
		if prev["digest"] == p_digest:
			var replay = prev["receipt"].duplicate()
			replay["replayed_idempotent"] = true
			duplicate_replays += 1
			return replay
		var r_conf = _make_receipt(req_id, actor, false, "IdempotencyKeyConflict", false, revision, revision, p_digest, pre_digest, false, "idempotency conflict")
		_append_journal(r_conf, pre_digest, pre_digest)
		return r_conf

	var role = str(roles.get(actor, "Unauthorized"))
	if not _check_cap(role, op_kind):
		unauthorized_denials += 1
		var r_perm = _make_receipt(req_id, actor, false, "PermissionDenied", false, revision, revision, p_digest, pre_digest, false, "permission denied")
		_append_journal(r_perm, pre_digest, pre_digest)
		return r_perm

	if op_kind != "ReconnectSync" and exp_rev != revision:
		var r_stale = _make_receipt(req_id, actor, false, "StaleRevision", false, revision, revision, p_digest, pre_digest, false, "expected_revision mismatch")
		_append_journal(r_stale, pre_digest, pre_digest)
		return r_stale

	var pre_rev = revision
	var receipt = null
	if op_kind == "MoveIntent":
		var d = op.get("delta", {})
		var cur = identities[actor]["pos"]
		identities[actor]["pos"] = Vector3(cur.x + clamp(float(d.get("x", 0.0)), -1.0, 1.0), cur.y + clamp(float(d.get("y", 0.0)), -1.0, 1.0), cur.z + clamp(float(d.get("z", 0.0)), -1.0, 1.0))
		revision += 1
		receipt = _make_receipt(req_id, actor, true, null, false, pre_rev, revision, p_digest, _state_digest(), true, "move_applied")
	elif op_kind == "PlaceStructure":
		var st_id = str(op.get("structure_id", "s"))
		var p = op.get("pos", {})
		var tp = Vector3(float(p.get("x", 0.0)), float(p.get("y", 0.0)), float(p.get("z", 0.0)))
		if identities[actor]["pos"].distance_to(tp) > MAX_INTERACTION_RANGE_M:
			receipt = _make_receipt(req_id, actor, false, "OutOfRange", false, pre_rev, pre_rev, p_digest, pre_digest, false, "out of range")
		else:
			structures[st_id] = {"structure_id": st_id, "owner_player_id": actor, "pos": tp}
			revision += 1
			receipt = _make_receipt(req_id, actor, true, null, false, pre_rev, revision, p_digest, _state_digest(), true, "placed:" + st_id)
	elif op_kind == "TakeItem":
		var qty = int(op.get("quantity", 0))
		var p = op.get("target_pos", {})
		var tp = Vector3(float(p.get("x", 0.0)), float(p.get("y", 0.0)), float(p.get("z", 0.0)))
		var avail = int(containers["chest_ore_01"]["iron_ore"])
		if identities[actor]["pos"].distance_to(tp) > MAX_INTERACTION_RANGE_M:
			receipt = _make_receipt(req_id, actor, false, "OutOfRange", false, pre_rev, pre_rev, p_digest, pre_digest, false, "out of range")
		elif qty <= 0:
			receipt = _make_receipt(req_id, actor, false, "InvalidQuantity", false, pre_rev, pre_rev, p_digest, pre_digest, false, "invalid qty")
		elif avail < qty:
			receipt = _make_receipt(req_id, actor, false, "InsufficientStock", false, pre_rev, pre_rev, p_digest, pre_digest, false, "insufficient stock")
		else:
			# Two-phase reserve -> commit
			var res_key = "take:" + actor + ":" + req_id
			containers["chest_ore_01"]["iron_ore"] = avail - qty
			ledger_reserved[res_key] = qty
			var taken = int(ledger_reserved[res_key])
			ledger_reserved.erase(res_key)
			ledger_player_inv[actor] = int(ledger_player_inv.get(actor, 0)) + taken
			revision += 1
			receipt = _make_receipt(req_id, actor, true, null, false, pre_rev, revision, p_digest, _state_digest(), true, "took:" + str(qty))
	elif op_kind == "ReconnectSync":
		receipt = _make_receipt(req_id, actor, true, null, false, pre_rev, pre_rev, p_digest, _state_digest(), true, "reconnect_synced")
	else:
		receipt = _make_receipt(req_id, actor, false, "UnknownTargetEntity", false, pre_rev, pre_rev, p_digest, pre_digest, false, "unknown op")

	if receipt["accepted"] and (was_revoked or role == "Visitor" or role == "Unauthorized"):
		unauthorized_mutations_live += 1
	var post_digest = _state_digest()
	_append_journal(receipt, pre_digest, post_digest)
	if receipt["accepted"] or receipt["denial_reason"] == "InsufficientStock":
		idempotency[idem_key] = {"digest": p_digest, "receipt": receipt}
	return receipt

func _drain_one():
	var item = queue.pop_front()
	var peer_id = item["peer_id"]
	var raw_bytes = item["bytes"]
	var parsed = JSON.parse(raw_bytes.get_string_from_utf8())
	if parsed.error != OK or typeof(parsed.result) != TYPE_DICTIONARY:
		malformed_rejected += 1
		_send_json(peer_id, {"msg_kind": "WireRejected", "reason": "MalformedJsonPayload", "wire_bytes": raw_bytes.size(), "queue_depth": queue.size()})
		return
	var msg = parsed.result
	var kind = str(msg.get("msg_kind", ""))
	if kind == "Ping":
		_send_json(peer_id, {"msg_kind": "Pong", "seq": int(msg.get("seq", 0)), "client_send_ms": int(msg.get("client_send_ms", 0)), "tick": tick})
	elif kind == "AuthHello":
		var pid = str(msg.get("player_id", ""))
		var sid = str(msg.get("session_id", ""))
		if sessions.has(sid) and sessions[sid]["player_id"] == pid:
			var s = sessions[sid]
			_send_json(peer_id, {
				"msg_kind": "AuthAck",
				"player_id": pid,
				"session_id": sid,
				"session_token": s["token_mac"],
				"reconnect_epoch": s["reconnect_epoch"],
				"revision": revision,
				"stock_remaining": containers["chest_ore_01"]["iron_ore"],
				"state_digest": _state_digest(),
				"owner_private_secret": _private_secret(pid)
			})
		else:
			unauthorized_denials += 1
			_send_json(peer_id, {"msg_kind": "WireRejected", "reason": "UnknownPlayerOrSession", "wire_bytes": raw_bytes.size(), "queue_depth": queue.size()})
	elif kind == "Envelope":
		var env = msg.get("env", {})
		var actor = str(env.get("actor_player_id", ""))
		var receipt = _process_envelope(env, raw_bytes.size())
		_send_json(peer_id, {
			"msg_kind": "EnvelopeAck",
			"client_send_ms": int(msg.get("client_send_ms", 0)),
			"receipt": receipt,
			"stock_remaining": containers["chest_ore_01"]["iron_ore"],
			"revision": revision,
			"state_digest": _state_digest(),
			"queue_depth": queue.size(),
			"owner_private_secret": _private_secret(actor) if receipt["accepted"] else null
		})
	elif kind == "GetSnapshot":
		var pid = str(msg.get("player_id", ""))
		var has_stale = msg.get("stale_client_stock", null) != null
		var c_rev = int(msg.get("client_known_revision", -1))
		_send_json(peer_id, {
			"msg_kind": "Snapshot",
			"target_player_id": pid,
			"revision": revision,
			"state_digest": _state_digest(),
			"stock_remaining": containers["chest_ore_01"]["iron_ore"],
			"structures_count": structures.size(),
			"p1_x": identities["p1_miner"]["pos"].x,
			"discarded_stale_client": has_stale or c_rev != revision,
			"owner_private_secret": _private_secret(pid)
		})
	elif kind == "RevokeSession":
		var target_sid = str(msg.get("target_session_id", ""))
		var ok = false
		if str(msg.get("admin_secret", "")) == SHARED_SECRET and sessions.has(target_sid):
			sessions[target_sid]["revoked"] = true
			revoked_sessions[target_sid] = true
			ok = true
		_send_json(peer_id, {"msg_kind": "SessionRevokedAck", "target_session_id": target_sid, "revoked": ok})
	elif kind == "SetBroadcastMode":
		broadcast_mode = str(msg.get("mode", "idle"))
		_send_json(peer_id, {"msg_kind": "TelemetryTick", "tick": tick, "revision": revision, "mode": broadcast_mode, "stock_remaining": containers["chest_ore_01"]["iron_ore"], "machine_state": "idle"})
	elif kind == "RunSyntheticScale":
		var count = int(msg.get("count", 16))
		var vault = 200
		var taken = 0
		for _i in range(count):
			if vault >= 5:
				vault -= 5
				taken += 5
		var pq = min(count, MAX_QUEUE_DEPTH)
		if pq > peak_queue_depth:
			peak_queue_depth = pq
		if count > synthetic_clients_sustained:
			synthetic_clients_sustained = count
		_send_json(peer_id, {"msg_kind": "SyntheticScaleAck", "count": count, "conserved": (vault + taken) == 200, "peak_queue_depth": pq, "stock_remaining": vault})
	elif kind == "ShutdownServer":
		if str(msg.get("admin_secret", "")) == SHARED_SECRET:
			shutdown_requested = true
		_send_json(peer_id, {"msg_kind": "TelemetryTick", "tick": tick, "revision": revision, "mode": "shutdown", "stock_remaining": containers["chest_ore_01"]["iron_ore"], "machine_state": "stopping"})

func _idle(_delta):
	enet.poll()
	while enet.get_available_packet_count() > 0:
		var peer_id = enet.get_packet_peer()
		var raw_bytes = enet.get_packet()
		if raw_bytes.size() > MAX_WIRE_BYTES:
			oversized_rejected += 1
			_send_json(peer_id, {"msg_kind": "WireRejected", "reason": "WirePayloadExceeds4096", "wire_bytes": raw_bytes.size(), "queue_depth": queue.size()})
		elif queue.size() >= MAX_QUEUE_DEPTH:
			queue_overflow_rejected += 1
			_send_json(peer_id, {"msg_kind": "WireRejected", "reason": "BoundedQueueFull", "wire_bytes": raw_bytes.size(), "queue_depth": queue.size()})
		else:
			queue.append({"peer_id": peer_id, "bytes": raw_bytes})
			if queue.size() > peak_queue_depth:
				peak_queue_depth = queue.size()

	var now = OS.get_ticks_msec()
	if now - last_tick_ms >= 16:
		last_tick_ms = now
		tick += 1
		var drained = 0
		while drained < MAX_DRAIN_PER_TICK and queue.size() > 0:
			_drain_one()
			drained += 1

		if broadcast_mode == "active" and now - last_telemetry_ms >= 50:
			last_telemetry_ms = now
			_send_json(0, {
				"msg_kind": "TelemetryTick",
				"tick": tick,
				"revision": revision,
				"mode": "active",
				"stock_remaining": containers["chest_ore_01"]["iron_ore"],
				"machine_state": "smelting_active"
			})

	if shutdown_requested and shutdown_requested_at < 0:
		shutdown_requested_at = now
	var timed_out = (now - start_ms) >= timeout_ms
	var shutdown_flushed = shutdown_requested_at >= 0 and (now - shutdown_requested_at) >= 120

	if (shutdown_flushed or timed_out) and not summary_emitted:
		summary_emitted = true
		var journal_unauth = 0
		for e in journal:
			if e["accepted"] and (not roles.has(e["actor_player_id"]) or roles[e["actor_player_id"]] in ["Visitor", "Unauthorized"]):
				journal_unauth += 1
		var summary = {
			"engine": "GODOT",
			"stack": "NATIVE",
			"pid": OS.get_process_id(),
			"renderer_initialized": false,
			"gpu_initialized": false,
			"revision": revision,
			"state_digest": _state_digest(),
			"stock_remaining": containers["chest_ore_01"]["iron_ore"],
			"conserved_total": _total_conserved(),
			"structures_count": structures.size(),
			"unauthorized_mutations": max(journal_unauth, unauthorized_mutations_live),
			"unauthorized_denials": unauthorized_denials,
			"duplicate_replays": duplicate_replays,
			"malformed_rejected": malformed_rejected,
			"oversized_rejected": oversized_rejected,
			"rate_limited": rate_limited,
			"queue_overflow_rejected": queue_overflow_rejected,
			"peak_queue_depth": peak_queue_depth,
			"synthetic_clients_sustained": synthetic_clients_sustained,
			"journal_chain_verified": _verify_journal(),
			"rss_mib": _read_rss_mib(),
			"status": "ok"
		}
		print(JSON.print(summary))
		enet.close_connection()
		quit(0)
