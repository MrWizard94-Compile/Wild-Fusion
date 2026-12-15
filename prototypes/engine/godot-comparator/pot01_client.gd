extends SceneTree

var _assets_dir := ""
var _shot_out := ""
var _bad_asset := ""
var _disable_collision := false

var _player: KinematicBody
var _step := 0
var _collision_blocked := false
var _raycast_hit := false

func _prep_visuals(node: Node) -> void:
	if node is VisualInstance and (node.name.begins_with("COL_") or node.name.begins_with("LOD1_")):
		node.visible = false
	for c in node.get_children():
		_prep_visuals(c)

func _collect_names(node: Node, out: Array) -> void:
	out.append(node.name)
	for c in node.get_children():
		_collect_names(c, out)

func _initialize() -> void:
	for a in OS.get_cmdline_args():
		if a.begins_with("--assets-dir="):
			_assets_dir = a.substr("--assets-dir=".length())
		elif a.begins_with("--shot="):
			_shot_out = a.substr("--shot=".length())
		elif a.begins_with("--bad-asset="):
			_bad_asset = a.substr("--bad-asset=".length())
		elif a == "--disable-collision":
			_disable_collision = true

	var loader := PackedSceneGLTF.new()
	if _bad_asset != "":
		var bad_node := loader.import_gltf_scene(_bad_asset, 0, 1000.0)
		if bad_node == null:
			printerr("GODOT_BAD_ASSET_IMPORT_FAILED:" + _bad_asset)
			quit(3)
			return

	var smelter := loader.import_gltf_scene(_assets_dir.plus_file("machine_smelter.glb"), 0, 1000.0)
	var bay := loader.import_gltf_scene(_assets_dir.plus_file("modular_bay.glb"), 0, 1000.0)
	var rig := loader.import_gltf_scene(_assets_dir.plus_file("worker_rig.glb"), 0, 1000.0)
	if smelter == null or bay == null or rig == null:
		printerr("GODOT_ASSET_IMPORT_FAILED")
		quit(3)
		return

	var s_names := []
	_collect_names(smelter, s_names)
	if not s_names.has("socket_output"):
		printerr("GODOT_MISSING_SOCKET:socket_output")
		quit(4)
		return

	_prep_visuals(smelter)
	_prep_visuals(bay)
	_prep_visuals(rig)

	var root := Spatial.new()
	root.name = "POT01GodotWorld"
	get_root().add_child(root)

	var env := Environment.new()
	env.background_mode = Environment.BG_COLOR
	env.background_color = Color(0.11, 0.15, 0.21, 1.0)
	env.ambient_light_color = Color(0.75, 0.78, 0.84, 1.0)
	env.ambient_light_energy = 0.65
	var we := WorldEnvironment.new()
	we.environment = env
	root.add_child(we)

	var sun := DirectionalLight.new()
	sun.light_energy = 1.5
	sun.rotation_degrees = Vector3(-42.0, 35.0, 0.0)
	root.add_child(sun)

	var terrain_mesh := MeshInstance.new()
	var plane := PlaneMesh.new()
	plane.size = Vector2(24.0, 24.0)
	var t_mat := SpatialMaterial.new()
	t_mat.albedo_color = Color(0.19, 0.27, 0.19, 1.0)
	terrain_mesh.mesh = plane
	terrain_mesh.material_override = t_mat
	terrain_mesh.translation = Vector3(0.0, -0.21, 0.0)
	root.add_child(terrain_mesh)

	root.add_child(bay)
	root.add_child(smelter)
	rig.translation = Vector3(-2.1, 0.0, 0.5)
	root.add_child(rig)

	if not _disable_collision:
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
	_player.name = "FirstPersonPlayer"
	var p_col := CollisionShape.new()
	var p_box := BoxShape.new()
	p_box.extents = Vector3(0.35, 0.8, 0.35)
	p_col.shape = p_box
	_player.add_child(p_col)
	_player.translation = Vector3(0.0, 0.9, 3.2)
	root.add_child(_player)

	var cam := Camera.new()
	cam.current = true
	cam.translation = Vector3(3.6, 2.8, 4.8)
	root.add_child(cam)
	cam.look_at(Vector3(-0.2, 0.8, 0.0), Vector3.UP)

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
	if _step < 24:
		return false
	if not _collision_blocked or not _raycast_hit:
		printerr("GODOT_POT01_VALIDATION_FAILED:collision=" + str(_collision_blocked) + ":raycast=" + str(_raycast_hit))
		quit(5)
		return true
	var shot_saved := false
	if _shot_out != "":
		var img := get_root().get_texture().get_data()
		img.flip_y()
		var err := img.save_png(_shot_out)
		if err != OK:
			printerr("GODOT_SAVE_PNG_FAILED:" + str(err))
			quit(6)
			return true
		shot_saved = true
	var out := {
		"engine": "GODOT",
		"godot_version": "3.5.2.stable.custom_build",
		"renderer_class": "vm_software_rasterizer_gles3_llvmpipe",
		"collision_blocked": _collision_blocked,
		"raycast_hit": _raycast_hit,
		"screenshot_saved": shot_saved,
		"status": "ok",
	}
	print(JSON.print(out))
	quit(0)
	return true
