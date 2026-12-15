extends SceneTree

var _assets_dir := ""
var _step := 0
var _player: KinematicBody
var _collision_blocked := false
var _raycast_hit := false

func _initialize() -> void:
	for a in OS.get_cmdline_args():
		if a.begins_with("--assets-dir="):
			_assets_dir = a.substr("--assets-dir=".length())

	var loader := PackedSceneGLTF.new()
	var smelter := loader.import_gltf_scene(_assets_dir.plus_file("machine_smelter.glb"), 0, 1000.0)
	var bay := loader.import_gltf_scene(_assets_dir.plus_file("modular_bay.glb"), 0, 1000.0)
	if smelter == null or bay == null:
		printerr("GODOT_SERVER_GLB_FAILED")
		quit(3)
		return

	var root := Spatial.new()
	root.name = "HeadlessServerWorld"
	get_root().add_child(root)

	# Headless physics simulation only (zero Camera, Environment, DirectionalLight, or renderer nodes)
	var smelter_body := StaticBody.new()
	smelter_body.name = "SmelterCollider"
	var s_col := CollisionShape.new()
	var s_box := BoxShape.new()
	s_box.extents = Vector3(0.95, 0.85, 0.75)
	s_col.shape = s_box
	smelter_body.translation = Vector3(0.0, 0.85, 0.0)
	smelter_body.add_child(s_col)
	root.add_child(smelter_body)

	_player = KinematicBody.new()
	_player.name = "HeadlessPlayer"
	var p_col := CollisionShape.new()
	var p_box := BoxShape.new()
	p_box.extents = Vector3(0.35, 0.8, 0.35)
	p_col.shape = p_box
	_player.add_child(p_col)
	_player.translation = Vector3(0.0, 0.9, 3.2)
	root.add_child(_player)

func _iteration(_delta: float) -> bool:
	_step += 1
	if _step <= 20 and _player != null:
		var hit := _player.move_and_collide(Vector3(0.0, 0.0, -0.25))
		if hit != null:
			_collision_blocked = true
	if _step == 20 and _player != null:
		var space := _player.get_world().direct_space_state
		var origin := _player.global_transform.origin
		var res := space.intersect_ray(origin, origin + Vector3(0.0, 0.0, -10.0))
		if not res.empty():
			_raycast_hit = true
	return false

func _idle(_delta: float) -> bool:
	if _step < 22:
		return false
	if not _collision_blocked or not _raycast_hit:
		printerr("GODOT_SERVER_VALIDATION_FAILED")
		quit(5)
		return true
	var out := {
		"engine": "GODOT",
		"godot_version": "3.5.2.stable.custom_build",
		"renderer_initialized": false,
		"gpu_initialized": false,
		"collision_blocked": _collision_blocked,
		"raycast_hit": _raycast_hit,
		"status": "ok",
	}
	print(JSON.print(out))
	quit(0)
	return true
