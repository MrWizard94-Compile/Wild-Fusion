extends SceneTree

var _stage := 0
var _shot_out := ""
var _smelter_path := ""
var _bay_path := ""
var _rig_path := ""
var _summary := {}

func _collect_names(node: Node, out: Array) -> void:
	out.append(node.name)
	if node is VisualInstance and (node.name.begins_with("COL_") or node.name.begins_with("LOD1_")):
		node.visible = false
	for c in node.get_children():
		_collect_names(c, out)

func _count_anims(node: Node) -> Array:
	var res := []
	if node is AnimationPlayer:
		for a in node.get_animation_list():
			res.append(a)
	for c in node.get_children():
		for x in _count_anims(c):
			res.append(x)
	return res

func _initialize() -> void:
	var args := OS.get_cmdline_args()
	for a in args:
		if a.begins_with("--smelter="):
			_smelter_path = a.substr("--smelter=".length())
		elif a.begins_with("--bay="):
			_bay_path = a.substr("--bay=".length())
		elif a.begins_with("--rig="):
			_rig_path = a.substr("--rig=".length())
		elif a.begins_with("--shot="):
			_shot_out = a.substr("--shot=".length())

	if _smelter_path == "" or _bay_path == "" or _rig_path == "":
		printerr("MISSING_ASSET_ARGS")
		quit(2)
		return

	var loader := PackedSceneGLTF.new()
	var root := Spatial.new()
	root.name = "AssetInspectionRoot"
	get_root().add_child(root)

	var env := Environment.new()
	env.background_mode = Environment.BG_COLOR
	env.background_color = Color(0.14, 0.17, 0.22, 1.0)
	env.ambient_light_color = Color(0.7, 0.72, 0.75, 1.0)
	env.ambient_light_energy = 0.65
	var we := WorldEnvironment.new()
	we.environment = env
	root.add_child(we)

	var sun := DirectionalLight.new()
	sun.light_energy = 1.6
	sun.rotation_degrees = Vector3(-45.0, 35.0, 0.0)
	root.add_child(sun)

	var smelter_node := loader.import_gltf_scene(_smelter_path, 0, 1000.0)
	var bay_node := loader.import_gltf_scene(_bay_path, 0, 1000.0)
	var rig_node := loader.import_gltf_scene(_rig_path, 0, 1000.0)
	if smelter_node == null or bay_node == null or rig_node == null:
		printerr("GLTF_RUNTIME_IMPORT_FAILED")
		quit(3)
		return

	root.add_child(bay_node)
	smelter_node.translation = Vector3(0.0, 0.0, 0.0)
	root.add_child(smelter_node)
	rig_node.translation = Vector3(-2.1, 0.0, 0.6)
	root.add_child(rig_node)

	var cam := Camera.new()
	cam.current = true
	cam.translation = Vector3(3.4, 2.8, 4.6)
	root.add_child(cam)
	cam.look_at(Vector3(-0.3, 0.8, 0.2), Vector3.UP)

	var smelter_names := []
	_collect_names(smelter_node, smelter_names)
	var rig_anims := _count_anims(rig_node)

	_summary = {
		"godot_version": Engine.get_version_info().string,
		"smelter_node_count": smelter_names.size(),
		"has_socket_input": smelter_names.has("socket_input"),
		"has_socket_output": smelter_names.has("socket_output"),
		"has_socket_power": smelter_names.has("socket_power"),
		"rig_animations": rig_anims,
		"status": "ok",
	}

func _idle(_delta: float) -> bool:
	_stage += 1
	if _stage < 4:
		return false
	if _shot_out != "":
		var img := get_root().get_texture().get_data()
		img.flip_y()
		var err := img.save_png(_shot_out)
		if err != OK:
			printerr("SAVE_PNG_FAILED:" + str(err))
			quit(4)
			return true
		_summary["screenshot_saved"] = true
		_summary["width"] = img.get_width()
		_summary["height"] = img.get_height()
	print("GODOT_INSPECT_JSON:" + JSON.print(_summary))
	quit(0)
	return true
