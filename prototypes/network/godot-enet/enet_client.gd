extends SceneTree

const SHARED_SECRET = "wf-m2-net-secret"
const OWNER_PRIVATE_SECRET = "OWNER_PRIVATE_SPAWN_SECTOR_7"

var enet = NetworkedMultiplayerENet.new()
var server_host = "127.0.0.1"
var server_port = 0
var role = "p1_core"
var timeout_ms = 15000
var target_session = "sess_p2"
var scale_count = 16

var start_ms = 0
var timer_ms = 0
var connected = false
var finished = false
var phase = 0
var waiting_reply = false
var session_token = ""
var reconnect_epoch = 1
var known_revision = 1
var final_stock = 0
var structures_count = 0
var state_digest = ""
var ack_latencies_ms = []
var owner_secret_visible = false
var owner_secret_leaked = false
var duplicate_replayed = false
var take_accepted = false
var take_denial_reason = null
var stale_retries = 0
var unauthorized_accepted = 0
var denials_seen = 0
var discarded_stale_client = false
var reconnect_converged = false
var malformed_rejections = 0
var oversized_rejections = 0
var rate_limited_rejections = 0
var queue_overflow_rejections = 0
var accepted_count = 0
var telemetry_ticks_received = 0
var synthetic_ack = null
var revoked_confirmed = false
var post_revoke_accepted = false
var post_revoke_denial = null
var rejected_auth = false
var rejected_forged_take = false
var last_take_env = null
var last_place_env = null
var last_sent_move_req = 0

func _parse_arg(args, prefix, fallback):
	for a in args:
		if a.begins_with(prefix):
			return a.substr(prefix.length())
	return fallback

func _now_ms():
	return OS.get_system_time_msecs()

func _send_raw(pool_bytes):
	enet.set_target_peer(1)
	enet.set_transfer_mode(NetworkedMultiplayerPeer.TRANSFER_MODE_RELIABLE)
	enet.put_packet(pool_bytes)

func _send_json(obj):
	_send_raw(JSON.print(obj).to_utf8())

func _make_env(actor, sid, tok, req_id, epoch, exp_rev, op):
	return {
		"schema_version": 1,
		"actor_player_id": actor,
		"session_id": sid,
		"session_token": tok,
		"request_id": req_id,
		"reconnect_epoch": epoch,
		"expected_revision": exp_rev,
		"payload_bytes": 256,
		"operation": op
	}

func _finish(timed_out):
	if finished:
		return
	finished = true
	var out = {
		"engine": "GODOT",
		"stack": "NATIVE",
		"role": role,
		"pid": OS.get_process_id(),
		"status": "timeout" if timed_out else "ok",
		"ack_latencies_ms": ack_latencies_ms,
		"owner_secret_visible": owner_secret_visible,
		"owner_secret_leaked": owner_secret_leaked,
		"duplicate_replayed": duplicate_replayed,
		"take_accepted": take_accepted,
		"take_denial_reason": take_denial_reason,
		"unauthorized_accepted": unauthorized_accepted,
		"denials_seen": denials_seen,
		"final_stock": final_stock,
		"structures_count": structures_count,
		"revision": known_revision,
		"state_digest": state_digest,
		"discarded_stale_client": discarded_stale_client,
		"reconnect_converged": reconnect_converged,
		"malformed_rejections": malformed_rejections,
		"oversized_rejections": oversized_rejections,
		"rate_limited_rejections": rate_limited_rejections,
		"queue_overflow_rejections": queue_overflow_rejections,
		"accepted_count": accepted_count,
		"telemetry_ticks_received": telemetry_ticks_received,
		"synthetic_ack": synthetic_ack,
		"revoked_confirmed": revoked_confirmed,
		"post_revoke_accepted": post_revoke_accepted,
		"post_revoke_denial": post_revoke_denial,
		"rejected_auth": rejected_auth,
		"rejected_forged_take": rejected_forged_take
	}
	print(JSON.print(out))
	enet.close_connection()
	quit(0)

func _initialize():
	var args = OS.get_cmdline_args()
	var srv = _parse_arg(args, "--server=", "127.0.0.1:0")
	var parts = srv.split(":")
	server_host = parts[0]
	server_port = int(parts[1]) if parts.size() > 1 else 0
	role = _parse_arg(args, "--role=", "p1_core")
	timeout_ms = int(_parse_arg(args, "--timeout-ms=", "15000"))
	target_session = _parse_arg(args, "--target-session=", "sess_p2")
	scale_count = int(_parse_arg(args, "--scale-count=", "16"))

	var err = enet.create_client(server_host, server_port)
	if err != OK:
		printerr("create_client failed: " + str(err))
		quit(1)
		return
	enet.connect("connection_succeeded", self, "_on_connected")
	start_ms = OS.get_ticks_msec()
	timer_ms = start_ms

func _on_connected():
	connected = true

func _handle_msg(msg):
	var kind = str(msg.get("msg_kind", ""))
	if kind == "Pong":
		ack_latencies_ms.append(max(0, _now_ms() - int(msg.get("client_send_ms", 0))))
		waiting_reply = false
		phase += 1
	elif kind == "AuthAck":
		session_token = str(msg.get("session_token", ""))
		reconnect_epoch = int(msg.get("reconnect_epoch", 1))
		known_revision = int(msg.get("revision", 1))
		final_stock = int(msg.get("stock_remaining", 0))
		state_digest = str(msg.get("state_digest", ""))
		var sec = msg.get("owner_private_secret", null)
		if str(msg.get("player_id", "")) == "p1_miner":
			owner_secret_visible = (sec == OWNER_PRIVATE_SECRET)
		elif sec != null:
			owner_secret_leaked = true
		waiting_reply = false
		phase += 1
	elif kind == "EnvelopeAck":
		var lat = max(0, _now_ms() - int(msg.get("client_send_ms", 0)))
		var r = msg.get("receipt", {})
		known_revision = int(msg.get("revision", known_revision))
		final_stock = int(msg.get("stock_remaining", final_stock))
		state_digest = str(msg.get("state_digest", state_digest))
		if not (role in ["p1_core", "p1_reconnect", "static_idle", "active_sweep", "synthetic_scale"]) and msg.get("owner_private_secret", null) != null:
			owner_secret_leaked = true
		if r.get("accepted", false):
			accepted_count += 1
		var dr = r.get("denial_reason", null)
		if role == "p1_core":
			ack_latencies_ms.append(lat)
			if phase == 7 and r.get("accepted", false):
				last_place_env = _make_env("p1_miner", "sess_p1", session_token, "req_p1_place_" + str(stale_retries), reconnect_epoch, int(r.get("pre_revision", known_revision)), {"kind": "PlaceStructure", "structure_id": "smelter_01", "archetype": "smelter", "pos": {"x": 2.0, "y": 0.0, "z": 0.0}})
				waiting_reply = false
				phase += 1
			elif phase == 8:
				if dr == "StaleRevision" and stale_retries < 4:
					stale_retries += 1
					waiting_reply = false
				else:
					take_accepted = bool(r.get("accepted", false)) and not bool(r.get("replayed_idempotent", false))
					take_denial_reason = dr
					if not bool(r.get("accepted", false)) and last_place_env != null:
						last_take_env = last_place_env
					waiting_reply = false
					phase += 1
			elif phase == 9:
				duplicate_replayed = bool(r.get("replayed_idempotent", false))
				waiting_reply = false
				phase += 1
			elif dr == "StaleRevision" and stale_retries < 4:
				stale_retries += 1
				waiting_reply = false
			else:
				waiting_reply = false
				phase += 1
		elif role == "p2_competitor":
			ack_latencies_ms.append(lat)
			if phase == 4:
				if dr == "StaleRevision" and stale_retries < 5:
					stale_retries += 1
					waiting_reply = false
				else:
					take_accepted = bool(r.get("accepted", false))
					take_denial_reason = dr
					waiting_reply = false
					phase += 1
			elif dr == "StaleRevision" and stale_retries < 5:
				stale_retries += 1
				waiting_reply = false
			else:
				waiting_reply = false
				phase += 1
		elif role == "p3_visitor":
			ack_latencies_ms.append(lat)
			if r.get("accepted", false):
				unauthorized_accepted += 1
			else:
				denials_seen += 1
			waiting_reply = false
			phase += 1
		elif role == "p1_reconnect" or role == "p4_observer":
			ack_latencies_ms.append(lat)
			waiting_reply = false
			phase += 1
		elif role == "abuse_probe":
			if dr == "RateLimitExceeded":
				rate_limited_rejections += 1
			elif dr == "PayloadTooLarge":
				oversized_rejections += 1
		elif role == "revoke_and_probe":
			post_revoke_accepted = bool(r.get("accepted", false))
			post_revoke_denial = dr
			waiting_reply = false
			phase += 1
		elif role == "neg_reject_check":
			if not bool(r.get("accepted", false)) and dr == "InvalidSessionToken":
				rejected_forged_take = true
			waiting_reply = false
			phase += 1
	elif kind == "Snapshot":
		known_revision = int(msg.get("revision", known_revision))
		state_digest = str(msg.get("state_digest", state_digest))
		final_stock = int(msg.get("stock_remaining", final_stock))
		structures_count = int(msg.get("structures_count", 0))
		var sec = msg.get("owner_private_secret", null)
		if str(msg.get("target_player_id", "")) == "p1_miner":
			owner_secret_visible = (sec == OWNER_PRIVATE_SECRET)
		elif sec != null:
			owner_secret_leaked = true
		if role == "p1_reconnect":
			discarded_stale_client = bool(msg.get("discarded_stale_client", false))
			reconnect_converged = discarded_stale_client and final_stock == 3 and structures_count >= 1 and state_digest != ""
		waiting_reply = false
		phase += 1
	elif kind == "WireRejected":
		var reason = str(msg.get("reason", ""))
		if role == "abuse_probe":
			if reason == "MalformedJsonPayload":
				malformed_rejections += 1
				if phase == 1:
					waiting_reply = false
					phase += 1
			elif reason == "WirePayloadExceeds4096":
				oversized_rejections += 1
				if phase == 2:
					waiting_reply = false
					phase += 1
			elif reason == "BoundedQueueFull":
				queue_overflow_rejections += 1
		elif role == "neg_reject_check" and reason == "UnknownPlayerOrSession":
			rejected_auth = true
			waiting_reply = false
			phase += 1
	elif kind == "SessionRevokedAck":
		revoked_confirmed = bool(msg.get("revoked", false))
		waiting_reply = false
		phase += 1
	elif kind == "TelemetryTick":
		var mode = str(msg.get("mode", ""))
		if mode == "active":
			telemetry_ticks_received += 1
		elif mode == "idle" and (role == "static_idle" or role == "active_sweep"):
			if phase == 1:
				waiting_reply = false
				phase += 1
				timer_ms = OS.get_ticks_msec()
			elif role == "active_sweep" and phase == 3:
				waiting_reply = false
				phase += 1
		elif mode == "shutdown" and role == "shutdown":
			_finish(false)
	elif kind == "SyntheticScaleAck":
		synthetic_ack = {
			"count": int(msg.get("count", 0)),
			"conserved": bool(msg.get("conserved", false)),
			"peak_queue_depth": int(msg.get("peak_queue_depth", 0)),
			"stock_remaining": int(msg.get("stock_remaining", 0))
		}
		waiting_reply = false
		phase += 1

func _idle(_delta):
	if finished:
		return
	enet.poll()
	var now_ticks = OS.get_ticks_msec()
	if (now_ticks - start_ms) >= timeout_ms:
		_finish(true)
		return
	while enet.get_available_packet_count() > 0:
		var raw = enet.get_packet()
		var parsed = JSON.parse(raw.get_string_from_utf8())
		if parsed.error == OK and typeof(parsed.result) == TYPE_DICTIONARY:
			_handle_msg(parsed.result)
	if finished or not connected:
		return
	if waiting_reply:
		if role == "shutdown" and (now_ticks - timer_ms) >= 450:
			_finish(false)
		return

	if role == "p1_core":
		if phase == 0:
			_send_json({"msg_kind": "AuthHello", "player_id": "p1_miner", "session_id": "sess_p1"})
			waiting_reply = true
		elif phase >= 1 and phase <= 3:
			_send_json({"msg_kind": "Ping", "seq": phase, "client_send_ms": _now_ms()})
			waiting_reply = true
		elif phase >= 4 and phase <= 6:
			var dx = 0.2 if phase == 6 else 0.5
			var env = _make_env("p1_miner", "sess_p1", session_token, "req_p1_mv_" + str(phase) + "_" + str(stale_retries), reconnect_epoch, known_revision, {"kind": "MoveIntent", "delta": {"x": dx, "y": 0.0, "z": 0.0}})
			_send_json({"msg_kind": "Envelope", "client_send_ms": _now_ms(), "env": env, "padding": ""})
			waiting_reply = true
		elif phase == 7:
			var env = _make_env("p1_miner", "sess_p1", session_token, "req_p1_place_" + str(stale_retries), reconnect_epoch, known_revision, {"kind": "PlaceStructure", "structure_id": "smelter_01", "archetype": "smelter", "pos": {"x": 2.0, "y": 0.0, "z": 0.0}})
			_send_json({"msg_kind": "Envelope", "client_send_ms": _now_ms(), "env": env, "padding": ""})
			waiting_reply = true
		elif phase == 8:
			var rid = "req_take_compete_p1" if stale_retries == 0 else ("req_take_compete_p1_r" + str(stale_retries))
			var env = _make_env("p1_miner", "sess_p1", session_token, rid, reconnect_epoch, known_revision, {"kind": "TakeItem", "container_id": "chest_ore_01", "item_id": "iron_ore", "quantity": 7, "target_pos": {"x": 1.5, "y": 0.0, "z": 0.0}})
			last_take_env = env
			_send_json({"msg_kind": "Envelope", "client_send_ms": _now_ms(), "env": env, "padding": ""})
			waiting_reply = true
		elif phase == 9:
			_send_json({"msg_kind": "Envelope", "client_send_ms": _now_ms(), "env": last_take_env, "padding": ""})
			waiting_reply = true
		elif phase == 10:
			_send_json({"msg_kind": "GetSnapshot", "player_id": "p1_miner", "stale_client_stock": null, "client_known_revision": known_revision})
			waiting_reply = true
		else:
			_finish(false)
	elif role == "p2_competitor":
		if phase == 0:
			_send_json({"msg_kind": "AuthHello", "player_id": "p2_builder", "session_id": "sess_p2"})
			waiting_reply = true
		elif phase == 1 or phase == 2:
			_send_json({"msg_kind": "Ping", "seq": 100 + phase, "client_send_ms": _now_ms()})
			waiting_reply = true
		elif phase == 3:
			var env = _make_env("p2_builder", "sess_p2", session_token, "req_p2_mv_" + str(stale_retries), reconnect_epoch, known_revision, {"kind": "MoveIntent", "delta": {"x": 0.25, "y": 0.0, "z": 0.0}})
			_send_json({"msg_kind": "Envelope", "client_send_ms": _now_ms(), "env": env, "padding": ""})
			waiting_reply = true
		elif phase == 4:
			var rid = "req_take_compete_p2" if stale_retries == 0 else ("req_take_compete_p2_r" + str(stale_retries))
			var env = _make_env("p2_builder", "sess_p2", session_token, rid, reconnect_epoch, known_revision, {"kind": "TakeItem", "container_id": "chest_ore_01", "item_id": "iron_ore", "quantity": 7, "target_pos": {"x": 1.0, "y": 0.0, "z": 0.0}})
			_send_json({"msg_kind": "Envelope", "client_send_ms": _now_ms(), "env": env, "padding": ""})
			waiting_reply = true
		elif phase == 5:
			_send_json({"msg_kind": "GetSnapshot", "player_id": "p2_builder", "stale_client_stock": null, "client_known_revision": known_revision})
			waiting_reply = true
		else:
			_finish(false)
	elif role == "p3_visitor":
		if phase == 0:
			_send_json({"msg_kind": "AuthHello", "player_id": "p3_visitor", "session_id": "sess_vis"})
			waiting_reply = true
		elif phase == 1:
			var env = _make_env("p3_visitor", "sess_vis", session_token, "req_vis_take", reconnect_epoch, known_revision, {"kind": "TakeItem", "container_id": "chest_ore_01", "item_id": "iron_ore", "quantity": 5, "target_pos": {"x": 0.5, "y": 0.0, "z": 0.0}})
			_send_json({"msg_kind": "Envelope", "client_send_ms": _now_ms(), "env": env, "padding": ""})
			waiting_reply = true
		elif phase == 2:
			var env = _make_env("p3_visitor", "sess_vis", session_token, "req_vis_place", reconnect_epoch, known_revision, {"kind": "PlaceStructure", "structure_id": "illegal_box", "archetype": "box", "pos": {"x": 1.0, "y": 0.0, "z": 0.0}})
			_send_json({"msg_kind": "Envelope", "client_send_ms": _now_ms(), "env": env, "padding": ""})
			waiting_reply = true
		elif phase == 3:
			var env = _make_env("p1_miner", "sess_p1", "forged_bad_mac_0000", "req_vis_forged", 1, known_revision, {"kind": "TakeItem", "container_id": "chest_ore_01", "item_id": "iron_ore", "quantity": 1, "target_pos": {"x": 0.5, "y": 0.0, "z": 0.0}})
			_send_json({"msg_kind": "Envelope", "client_send_ms": _now_ms(), "env": env, "padding": ""})
			waiting_reply = true
		elif phase == 4:
			_send_json({"msg_kind": "GetSnapshot", "player_id": "p3_visitor", "stale_client_stock": null, "client_known_revision": known_revision})
			waiting_reply = true
		else:
			_finish(false)
	elif role == "p1_reconnect":
		if phase == 0:
			_send_json({"msg_kind": "AuthHello", "player_id": "p1_miner", "session_id": "sess_p1"})
			waiting_reply = true
		elif phase == 1:
			_send_json({"msg_kind": "GetSnapshot", "player_id": "p1_miner", "stale_client_stock": 99, "client_known_revision": 0})
			waiting_reply = true
		elif phase == 2:
			var env = _make_env("p1_miner", "sess_p1", session_token, "req_p1_reconn_sync", reconnect_epoch, 0, {"kind": "ReconnectSync", "client_known_revision": 0})
			_send_json({"msg_kind": "Envelope", "client_send_ms": _now_ms(), "env": env, "padding": ""})
			waiting_reply = true
		elif phase == 3:
			var env = _make_env("p1_miner", "sess_p1", session_token, "req_p1_reconn_mv", reconnect_epoch, known_revision, {"kind": "MoveIntent", "delta": {"x": 0.1, "y": 0.0, "z": 0.0}})
			_send_json({"msg_kind": "Envelope", "client_send_ms": _now_ms(), "env": env, "padding": ""})
			waiting_reply = true
		else:
			_finish(false)
	elif role == "p4_observer":
		if phase == 0:
			_send_json({"msg_kind": "AuthHello", "player_id": "p2_builder", "session_id": "sess_p2"})
			waiting_reply = true
		elif phase >= 1 and phase <= 3:
			_send_json({"msg_kind": "Ping", "seq": 400 + phase, "client_send_ms": _now_ms()})
			waiting_reply = true
		elif phase == 4:
			_send_json({"msg_kind": "GetSnapshot", "player_id": "p2_builder", "stale_client_stock": null, "client_known_revision": known_revision})
			waiting_reply = true
		else:
			_finish(false)
	elif role == "abuse_probe":
		if phase == 0:
			_send_json({"msg_kind": "AuthHello", "player_id": "p3_visitor", "session_id": "sess_vis"})
			waiting_reply = true
		elif phase == 1:
			_send_raw("{not-valid-json-m2-probe".to_utf8())
			waiting_reply = true
		elif phase == 2:
			var pad = ""
			for _k in range(48):
				pad += "XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX"
			var env = _make_env("p3_visitor", "sess_vis", session_token, "req_oversized", reconnect_epoch, known_revision, {"kind": "TakeItem", "container_id": "chest_ore_01", "item_id": "iron_ore", "quantity": 1, "target_pos": {"x": 0.5, "y": 0.0, "z": 0.0}})
			_send_json({"msg_kind": "Envelope", "client_send_ms": _now_ms(), "env": env, "padding": pad})
			waiting_reply = true
		elif phase == 3:
			for i in range(110):
				var env = _make_env("p3_visitor", "sess_vis", session_token, "req_flood_" + str(i), reconnect_epoch, known_revision, {"kind": "TakeItem", "container_id": "chest_ore_01", "item_id": "iron_ore", "quantity": 1, "target_pos": {"x": 0.5, "y": 0.0, "z": 0.0}})
				_send_json({"msg_kind": "Envelope", "client_send_ms": _now_ms(), "env": env, "padding": ""})
			timer_ms = now_ticks
			phase = 4
		elif phase == 4:
			if (now_ticks - timer_ms) >= 1600:
				_finish(false)
	elif role == "static_idle":
		if phase == 0:
			_send_json({"msg_kind": "AuthHello", "player_id": "p1_miner", "session_id": "sess_p1"})
			waiting_reply = true
		elif phase == 1:
			_send_json({"msg_kind": "SetBroadcastMode", "mode": "idle"})
			waiting_reply = true
		elif phase == 2:
			if (now_ticks - timer_ms) >= 2000:
				_finish(false)
	elif role == "active_sweep":
		if phase == 0:
			_send_json({"msg_kind": "AuthHello", "player_id": "p1_miner", "session_id": "sess_p1"})
			waiting_reply = true
		elif phase == 1:
			_send_json({"msg_kind": "SetBroadcastMode", "mode": "active"})
			timer_ms = now_ticks
			phase = 2
		elif phase == 2:
			var elapsed = now_ticks - timer_ms
			var target_moves = int(elapsed / 250)
			if target_moves > last_sent_move_req and last_sent_move_req < 8:
				last_sent_move_req += 1
				var env = _make_env("p1_miner", "sess_p1", session_token, "req_act_mv_" + str(last_sent_move_req), reconnect_epoch, known_revision, {"kind": "MoveIntent", "delta": {"x": 0.05, "y": 0.0, "z": 0.0}})
				_send_json({"msg_kind": "Envelope", "client_send_ms": _now_ms(), "env": env, "padding": ""})
			if elapsed >= 2000:
				_send_json({"msg_kind": "SetBroadcastMode", "mode": "idle"})
				waiting_reply = true
				phase = 3
		else:
			_finish(false)
	elif role == "synthetic_scale":
		if phase == 0:
			_send_json({"msg_kind": "AuthHello", "player_id": "p1_miner", "session_id": "sess_p1"})
			waiting_reply = true
		elif phase == 1:
			_send_json({"msg_kind": "RunSyntheticScale", "count": scale_count})
			waiting_reply = true
		else:
			_finish(false)
	elif role == "revoke_and_probe":
		if phase == 0:
			_send_json({"msg_kind": "AuthHello", "player_id": "p2_builder", "session_id": target_session})
			waiting_reply = true
		elif phase == 1:
			_send_json({"msg_kind": "RevokeSession", "target_session_id": target_session, "admin_secret": SHARED_SECRET})
			waiting_reply = true
		elif phase == 2:
			var env = _make_env("p2_builder", target_session, session_token, "req_after_revoke", reconnect_epoch, known_revision, {"kind": "TakeItem", "container_id": "chest_ore_01", "item_id": "iron_ore", "quantity": 1, "target_pos": {"x": 0.5, "y": 0.0, "z": 0.0}})
			_send_json({"msg_kind": "Envelope", "client_send_ms": _now_ms(), "env": env, "padding": ""})
			waiting_reply = true
		else:
			_finish(false)
	elif role == "neg_reject_check":
		if phase == 0:
			_send_json({"msg_kind": "AuthHello", "player_id": "nobody", "session_id": "sess_bad"})
			waiting_reply = true
		elif phase == 1:
			var env = _make_env("p1_miner", "sess_p1", "bad_forged_mac", "req_neg_forged", 1, 1, {"kind": "TakeItem", "container_id": "chest_ore_01", "item_id": "iron_ore", "quantity": 1, "target_pos": {"x": 0.5, "y": 0.0, "z": 0.0}})
			_send_json({"msg_kind": "Envelope", "client_send_ms": _now_ms(), "env": env, "padding": ""})
			waiting_reply = true
		else:
			_finish(false)
	elif role == "shutdown":
		_send_json({"msg_kind": "ShutdownServer", "admin_secret": SHARED_SECRET})
		timer_ms = now_ticks
		waiting_reply = true
	else:
		_finish(false)
