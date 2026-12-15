import os
import sys
import bpy


def clear_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def make_pbr_material(name, base_color, metallic=0.5, roughness=0.5):
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    if bsdf:
        bsdf.inputs["Base Color"].default_value = base_color
        bsdf.inputs["Metallic"].default_value = metallic
        bsdf.inputs["Roughness"].default_value = roughness
    return mat


def add_cube(name, location, scale, mat):
    bpy.ops.mesh.primitive_cube_add(size=1.0, calc_uvs=True, location=location)
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = scale
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    if mat:
        obj.data.materials.append(mat)
    return obj


def add_socket(name, location, parent=None):
    empty = bpy.data.objects.new(name, None)
    empty.empty_display_type = "PLAIN_AXES"
    empty.empty_display_size = 0.25
    empty.location = location
    bpy.context.collection.objects.link(empty)
    if parent is not None:
        empty.parent = parent
    return empty


def export_glb(filepath, export_animations=False):
    os.makedirs(os.path.dirname(filepath), exist_ok=True)
    bpy.ops.export_scene.gltf(
        filepath=filepath,
        export_format="GLB",
        export_texcoords=True,
        export_normals=True,
        export_materials="EXPORT",
        export_extras=True,
        export_animations=export_animations,
        export_nla_strips=export_animations,
    )


def build_machine_smelter(out_root, omit_socket_output=False, glb_override=None, save_blend=True):
    clear_scene()
    iron = make_pbr_material("SmelterIron", (0.28, 0.34, 0.40, 1.0), metallic=0.75, roughness=0.42)
    core_accent = make_pbr_material("SmelterGlow", (0.85, 0.38, 0.08, 1.0), metallic=0.1, roughness=0.6)

    lod0 = add_cube("LOD0_smelter", (0.0, 0.0, 0.8), (1.8, 1.4, 1.6), iron)
    chimney = add_cube("LOD0_smelter_chimney", (0.4, 0.0, 1.05), (0.45, 0.45, 1.1), core_accent)
    chimney.parent = lod0

    add_cube("LOD1_smelter", (0.0, 0.0, 0.8), (1.8, 1.4, 1.6), iron)
    add_cube("COL_smelter", (0.0, 0.0, 0.85), (1.9, 1.5, 1.7), None)

    add_socket("socket_input", (-1.0, 0.0, 0.5), parent=lod0)
    if not omit_socket_output:
        add_socket("socket_output", (1.0, 0.0, 0.5), parent=lod0)
    add_socket("socket_power", (0.0, 0.8, 1.1), parent=lod0)

    if save_blend:
        blend_path = os.path.join(out_root, "sources", "machine_smelter.blend")
        os.makedirs(os.path.dirname(blend_path), exist_ok=True)
        bpy.ops.wm.save_as_mainfile(filepath=blend_path)

    glb_path = glb_override or os.path.join(out_root, "exports", "machine_smelter.glb")
    export_glb(glb_path, export_animations=False)


def build_modular_bay(out_root):
    clear_scene()
    concrete = make_pbr_material("BayConcrete", (0.38, 0.40, 0.42, 1.0), metallic=0.05, roughness=0.85)
    steel = make_pbr_material("BaySteel", (0.20, 0.24, 0.28, 1.0), metallic=0.8, roughness=0.35)

    floor = add_cube("LOD0_bay", (0.0, 0.0, -0.1), (4.0, 4.0, 0.2), concrete)
    p1 = add_cube("LOD0_bay_post_nw", (-1.8, 1.8, 1.2), (0.25, 0.25, 2.4), steel)
    p2 = add_cube("LOD0_bay_post_ne", (1.8, 1.8, 1.2), (0.25, 0.25, 2.4), steel)
    p1.parent = floor
    p2.parent = floor

    add_cube("COL_bay", (0.0, 0.0, -0.1), (4.0, 4.0, 0.2), None)
    add_socket("socket_north", (0.0, 2.0, 0.0), parent=floor)
    add_socket("socket_south", (0.0, -2.0, 0.0), parent=floor)

    blend_path = os.path.join(out_root, "sources", "modular_bay.blend")
    os.makedirs(os.path.dirname(blend_path), exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=blend_path)
    export_glb(os.path.join(out_root, "exports", "modular_bay.glb"), export_animations=False)


def build_worker_rig(out_root):
    clear_scene()
    suit = make_pbr_material("WorkerSuit", (0.18, 0.42, 0.65, 1.0), metallic=0.2, roughness=0.65)

    arm_data = bpy.data.armatures.new("WorkerRig")
    arm_obj = bpy.data.objects.new("WorkerRig", arm_data)
    bpy.context.collection.objects.link(arm_obj)
    bpy.context.view_layer.objects.active = arm_obj

    bpy.ops.object.mode_set(mode="EDIT")
    root_b = arm_data.edit_bones.new("root")
    root_b.head = (0.0, 0.0, 0.0)
    root_b.tail = (0.0, 0.0, 0.5)

    spine_b = arm_data.edit_bones.new("spine")
    spine_b.head = (0.0, 0.0, 0.5)
    spine_b.tail = (0.0, 0.0, 1.25)
    spine_b.parent = root_b

    arm_b = arm_data.edit_bones.new("arm_r")
    arm_b.head = (0.3, 0.0, 1.1)
    arm_b.tail = (0.75, 0.0, 0.9)
    arm_b.parent = spine_b
    bpy.ops.object.mode_set(mode="OBJECT")

    mesh_obj = add_cube("LOD0_worker", (0.0, 0.0, 0.85), (0.65, 0.45, 1.6), suit)
    mesh_obj.parent = arm_obj
    mod = mesh_obj.modifiers.new(name="Armature", type="ARMATURE")
    mod.object = arm_obj

    vg_root = mesh_obj.vertex_groups.new(name="root")
    vg_spine = mesh_obj.vertex_groups.new(name="spine")
    vg_arm = mesh_obj.vertex_groups.new(name="arm_r")
    for v in mesh_obj.data.vertices:
        z = v.co.z
        x = v.co.x
        if z < 0.55:
            vg_root.add([v.index], 1.0, "REPLACE")
        elif x > 0.15 and z > 0.9:
            vg_arm.add([v.index], 0.8, "REPLACE")
            vg_spine.add([v.index], 0.2, "REPLACE")
        else:
            vg_spine.add([v.index], 1.0, "REPLACE")

    socket = add_socket("socket_tool", (0.75, 0.0, 0.9), parent=arm_obj)
    socket.parent_type = "BONE"
    socket.parent_bone = "arm_r"
    socket.location = (0.0, 0.45, 0.0)

    # Create idle_breathe and work_swing NLA strips
    bpy.context.view_layer.objects.active = arm_obj
    arm_obj.animation_data_create()
    for clip_name, angle in [("idle_breathe", 0.08), ("work_swing", 0.65)]:
        act = bpy.data.actions.new(name=clip_name)
        arm_obj.animation_data.action = act
        pb = arm_obj.pose.bones["arm_r"]
        pb.rotation_mode = "XYZ"
        pb.rotation_euler = (0.0, 0.0, 0.0)
        pb.keyframe_insert(data_path="rotation_euler", frame=1)
        pb.rotation_euler = (angle, 0.0, 0.0)
        pb.keyframe_insert(data_path="rotation_euler", frame=15)
        pb.rotation_euler = (0.0, 0.0, 0.0)
        pb.keyframe_insert(data_path="rotation_euler", frame=30)
        track = arm_obj.animation_data.nla_tracks.new()
        track.name = clip_name
        strip = track.strips.new(clip_name, 1, act)
        strip.action_frame_end = 30
        arm_obj.animation_data.action = None

    blend_path = os.path.join(out_root, "sources", "worker_rig.blend")
    os.makedirs(os.path.dirname(blend_path), exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=blend_path)
    export_glb(os.path.join(out_root, "exports", "worker_rig.glb"), export_animations=True)


def main():
    out_root = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
    only_family = None
    for arg in sys.argv:
        if arg.startswith("--out-root="):
            out_root = os.path.abspath(arg.split("=", 1)[1])
        elif arg.startswith("--only="):
            only_family = arg.split("=", 1)[1]

    if only_family in (None, "smelter"):
        build_machine_smelter(out_root)
        build_machine_smelter(
            out_root,
            omit_socket_output=True,
            glb_override=os.path.join(out_root, "fixtures", "missing_socket_smelter.glb"),
            save_blend=False,
        )
        corrupt_path = os.path.join(out_root, "fixtures", "corrupt_mesh.glb")
        os.makedirs(os.path.dirname(corrupt_path), exist_ok=True)
        with open(corrupt_path, "wb") as f:
            f.write(b"NOT_GLTF_CORRUPT")

    if only_family in (None, "bay"):
        build_modular_bay(out_root)

    if only_family in (None, "worker_rig"):
        build_worker_rig(out_root)

    print("ASSETS_BUILT_OK:" + out_root)


if __name__ == "__main__":
    main()
