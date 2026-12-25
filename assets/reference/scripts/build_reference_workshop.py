#!/usr/bin/env python3
"""Wild Fusion — Milestone M5 (WP-503 / AP-503-01)
Original $0 Blender 4.0.2 procedural asset generator for D-35 Treatment A
("Abandoned industrial frontier") reference visual vertical slice.

Generates:
  - 4 editable .blend sources in assets/reference/sources/
  - 4 binary .glb exports in assets/reference/exports/ (LOD0, LOD1, COL, sockets, state beacons)
  - 2 negative-control .glb fixtures in assets/reference/negative-fixtures/
  - 3 real Cycles 1280x720 PNG captures in assets/reference/captures/
    (terrace_day.png, workshop_active_night.png, workshop_fault_power_cut.png)
  - assets/reference/build-telemetry.v1.0.json (measured build/export/render timings & counts)

Usage:
  blender --background --python assets/reference/scripts/build_reference_workshop.py
"""
from __future__ import annotations

import hashlib
import json
import math
import time
from pathlib import Path

import bpy
import bmesh
from mathutils import Euler, Vector

ROOT = Path(__file__).resolve().parents[3]
REF_DIR = ROOT / "assets" / "reference"
SOURCES_DIR = REF_DIR / "sources"
EXPORTS_DIR = REF_DIR / "exports"
CAPTURES_DIR = REF_DIR / "captures"
NEG_DIR = REF_DIR / "negative-fixtures"

# D-35 Treatment A ("Abandoned industrial frontier") palette
PALETTE = {
    "slate_steel": "#263238",      # Primary industrial steel
    "weathered_sage": "#78836A",   # Secondary painted paneling / oxidized metal
    "amber_accent": "#C6A56D",     # Safety / enamel accent
    "slate_concrete": "#C9C5B8",   # Weathered concrete pads & curbing
    "terrace_ground": "#626E58",   # Frontier moss-earth terrace
    "basalt_rock": "#3A4240",      # Terraced rock ledges
    "active_glow": "#F5A623",      # Warm amber operational hearth / beacon
    "fault_glow": "#FF3B1F",       # High-contrast red-orange fault strobe
    "dead_hearth": "#181C20",      # Extinguished hearth during power cut
}


def hex_to_linear(hx: str) -> tuple[float, float, float, float]:
    hx = hx.lstrip("#")
    rgb = [int(hx[i : i + 2], 16) / 255.0 for i in (0, 2, 4)]
    lin = [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in rgb]
    return (lin[0], lin[1], lin[2], 1.0)


def sha256_file(p: Path) -> str:
    h = hashlib.sha256()
    with p.open("rb") as f:
        while chunk := f.read(65536):
            h.update(chunk)
    return h.hexdigest()


def reset_scene() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.unit_settings.system = "METRIC"
    scene.unit_settings.scale_length = 1.0


def make_material(
    name: str,
    hex_color: str,
    metallic: float = 0.0,
    roughness: float = 0.65,
    emission_hex: str | None = None,
    emission_strength: float = 0.0,
) -> bpy.types.Material:
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = hex_to_linear(hex_color)
    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["Roughness"].default_value = roughness
    if emission_hex and emission_strength > 0.0:
        if "Emission Color" in bsdf.inputs:
            bsdf.inputs["Emission Color"].default_value = hex_to_linear(emission_hex)
            bsdf.inputs["Emission Strength"].default_value = emission_strength
        elif "Emission" in bsdf.inputs:
            bsdf.inputs["Emission"].default_value = hex_to_linear(emission_hex)
            bsdf.inputs["Emission Strength"].default_value = emission_strength
    return mat


def add_box(
    bm: bmesh.types.BMesh,
    center: tuple[float, float, float],
    size: tuple[float, float, float],
    mat_idx: int = 0,
    rot_euler: tuple[float, float, float] = (0.0, 0.0, 0.0),
) -> None:
    tmp = bmesh.new()
    bmesh.ops.create_cube(tmp, size=1.0)
    sx, sy, sz = size
    for v in tmp.verts:
        v.co.x *= sx
        v.co.y *= sy
        v.co.z *= sz
    if any(abs(a) > 1e-6 for a in rot_euler):
        rot_m = Euler(rot_euler, "XYZ").to_matrix().to_4x4()
        bmesh.ops.transform(tmp, matrix=rot_m, verts=tmp.verts)
    cx, cy, cz = center
    for v in tmp.verts:
        v.co.x += cx
        v.co.y += cy
        v.co.z += cz
    vmap = [bm.verts.new(v.co) for v in tmp.verts]
    for f in tmp.faces:
        nf = bm.faces.new([vmap[v.index] for v in f.verts])
        nf.material_index = mat_idx
    tmp.free()


def add_cylinder(
    bm: bmesh.types.BMesh,
    center: tuple[float, float, float],
    radius_bottom: float,
    radius_top: float,
    depth: float,
    segments: int = 12,
    mat_idx: int = 0,
    rot_euler: tuple[float, float, float] = (0.0, 0.0, 0.0),
) -> None:
    tmp = bmesh.new()
    bmesh.ops.create_cone(
        tmp,
        cap_ends=True,
        cap_tris=False,
        segments=segments,
        radius1=radius_bottom,
        radius2=radius_top,
        depth=depth,
    )
    if any(abs(a) > 1e-6 for a in rot_euler):
        rot_m = Euler(rot_euler, "XYZ").to_matrix().to_4x4()
        bmesh.ops.transform(tmp, matrix=rot_m, verts=tmp.verts)
    cx, cy, cz = center
    for v in tmp.verts:
        v.co.x += cx
        v.co.y += cy
        v.co.z += cz
    vmap = [bm.verts.new(v.co) for v in tmp.verts]
    for f in tmp.faces:
        nf = bm.faces.new([vmap[v.index] for v in f.verts])
        nf.material_index = mat_idx
    tmp.free()


def create_mesh_object(
    name: str, bm: bmesh.types.BMesh, materials: list[bpy.types.Material]
) -> tuple[bpy.types.Object, int]:
    bmesh.ops.triangulate(bm, faces=bm.faces[:])
    tri_count = len(bm.faces)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    for m in materials:
        mesh.materials.append(m)
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)
    return obj, tri_count


def create_empty(name: str, loc: tuple[float, float, float]) -> bpy.types.Object:
    e = bpy.data.objects.new(name, None)
    e.empty_display_type = "PLAIN_AXES"
    e.empty_display_size = 0.35
    e.location = loc
    bpy.context.collection.objects.link(e)
    return e


def build_smelter_objects(
    state: str = "active",
    include_power_socket: bool = True,
    prefix: str = "",
) -> dict:
    """Build original squat refractory smelter (D-35 Treatment A), <= 4 materials."""
    m_steel = make_material(f"{prefix}Mat_SmelterSteel", PALETTE["slate_steel"], metallic=0.72, roughness=0.52)
    m_sage = make_material(f"{prefix}Mat_SmelterPanel", PALETTE["weathered_sage"], metallic=0.35, roughness=0.62)
    m_amber = make_material(f"{prefix}Mat_SmelterAccent", PALETTE["amber_accent"], metallic=0.2, roughness=0.45)
    if state == "fault":
        m_beacon = make_material(
            f"{prefix}Mat_SmelterState",
            PALETTE["fault_glow"],
            metallic=0.1,
            roughness=0.25,
            emission_hex=PALETTE["fault_glow"],
            emission_strength=14.0,
        )
    elif state == "day":
        m_beacon = make_material(
            f"{prefix}Mat_SmelterState",
            PALETTE["active_glow"],
            metallic=0.1,
            roughness=0.3,
            emission_hex=PALETTE["active_glow"],
            emission_strength=4.5,
        )
    else:
        m_beacon = make_material(
            f"{prefix}Mat_SmelterState",
            PALETTE["active_glow"],
            metallic=0.1,
            roughness=0.25,
            emission_hex=PALETTE["active_glow"],
            emission_strength=11.0,
        )
    mats = [m_steel, m_sage, m_amber, m_beacon]

    # LOD0 detailed industrial smelter
    bm0 = bmesh.new()
    # Heavy plinth base & 4 corner anchor feet
    add_box(bm0, (0.0, 0.0, 0.22), (3.4, 3.0, 0.44), mat_idx=0)
    for sx in (-1.55, 1.55):
        for sy in (-1.35, 1.35):
            add_box(bm0, (sx, sy, 0.14), (0.42, 0.42, 0.28), mat_idx=2)
    # Main refractory chamber
    add_box(bm0, (0.0, 0.0, 1.35), (2.8, 2.4, 1.82), mat_idx=1)
    # Structural cast-iron ribs (offset >= 0.04m proud, zero Z-fighting)
    for rx in (-1.1, -0.35, 0.35, 1.1):
        add_box(bm0, (rx, 0.0, 1.35), (0.16, 2.54, 1.88), mat_idx=0)
    # Sloped upper thermal hood
    add_box(bm0, (0.0, 0.0, 2.46), (2.4, 2.0, 0.40), mat_idx=0)
    # Exhaust flue stack + flange collars
    add_cylinder(bm0, (-0.55, 0.2, 3.65), 0.42, 0.34, 2.0, segments=16, mat_idx=0)
    add_cylinder(bm0, (-0.55, 0.2, 2.85), 0.50, 0.50, 0.12, segments=16, mat_idx=2)
    add_cylinder(bm0, (-0.55, 0.2, 4.45), 0.44, 0.44, 0.12, segments=16, mat_idx=2)
    # Secondary vent pipe
    add_cylinder(bm0, (0.65, 0.35, 3.15), 0.22, 0.20, 1.1, segments=12, mat_idx=1)
    # Side input ore hopper chute (left -X)
    add_box(bm0, (-1.75, 0.0, 1.45), (0.70, 1.15, 0.85), mat_idx=0)
    add_box(bm0, (-1.85, 0.0, 2.05), (0.88, 1.32, 0.35), mat_idx=2)
    # Right output ingot trough (+X)
    add_box(bm0, (1.72, 0.0, 0.88), (0.65, 0.95, 0.52), mat_idx=0)
    add_box(bm0, (1.82, 0.0, 1.18), (0.48, 0.78, 0.10), mat_idx=2)
    # Front furnace hearth recess & viewport grate (-Y front)
    add_box(bm0, (0.0, -1.25, 1.18), (1.36, 0.16, 0.86), mat_idx=0)
    if state != "fault":
        # Glowing hearth ember window (proud by 0.05m from recess frame)
        add_box(bm0, (0.0, -1.32, 1.18), (1.06, 0.08, 0.56), mat_idx=3)
    else:
        # Darkened extinguished hearth
        add_box(bm0, (0.0, -1.32, 1.18), (1.06, 0.08, 0.56), mat_idx=0)
    # Hearth grate bars (proud of ember plane by 0.06m)
    for gx in (-0.36, 0.0, 0.36):
        add_box(bm0, (gx, -1.38, 1.18), (0.06, 0.06, 0.62), mat_idx=0)
    # Safety bumper rail across front plinth
    add_box(bm0, (0.0, -1.56, 0.44), (3.1, 0.10, 0.14), mat_idx=2)
    # Electrical junction box (rear +Y)
    add_box(bm0, (0.4, 1.32, 1.10), (0.62, 0.24, 0.72), mat_idx=0)
    add_box(bm0, (0.4, 1.46, 1.10), (0.44, 0.06, 0.46), mat_idx=2)
    # Beacon mast on right shoulder (+X, -Y)
    add_cylinder(bm0, (1.15, -0.85, 3.25), 0.07, 0.07, 1.35, segments=10, mat_idx=0)
    if state == "fault":
        # Non-color distinct FAULT X-crossbar hazard beacon
        add_box(bm0, (1.15, -0.85, 4.02), (0.76, 0.16, 0.18), mat_idx=3, rot_euler=(0.0, math.radians(45), 0.0))
        add_box(bm0, (1.15, -0.85, 4.02), (0.76, 0.16, 0.18), mat_idx=3, rot_euler=(0.0, math.radians(-45), 0.0))
    else:
        # Non-color distinct ACTIVE upright diamond beacon
        add_box(bm0, (1.15, -0.85, 4.02), (0.44, 0.44, 0.44), mat_idx=3, rot_euler=(0.0, math.radians(45), math.radians(45)))

    lod0, tris0 = create_mesh_object(f"{prefix}LOD0_Smelter", bm0, mats)

    # LOD1 simplified silhouette (<= 1800 tris)
    bm1 = bmesh.new()
    add_box(bm1, (0.0, 0.0, 0.22), (3.4, 3.0, 0.44), mat_idx=0)
    add_box(bm1, (0.0, 0.0, 1.35), (2.8, 2.4, 1.82), mat_idx=1)
    add_box(bm1, (0.0, 0.0, 2.46), (2.4, 2.0, 0.40), mat_idx=0)
    add_cylinder(bm1, (-0.55, 0.2, 3.65), 0.42, 0.34, 2.0, segments=8, mat_idx=0)
    add_box(bm1, (-1.75, 0.0, 1.45), (0.70, 1.15, 0.85), mat_idx=0)
    add_box(bm1, (1.72, 0.0, 0.88), (0.65, 0.95, 0.52), mat_idx=0)
    lod1, tris1 = create_mesh_object(f"{prefix}LOD1_Smelter", bm1, mats)

    # Collision box hull
    bm_col = bmesh.new()
    add_box(bm_col, (0.0, 0.0, 1.75), (3.8, 3.2, 3.5), mat_idx=0)
    col, tris_col = create_mesh_object(f"{prefix}COL_Smelter", bm_col, [m_steel])

    objs = [lod0, lod1, col]
    sockets = [
        create_empty(f"{prefix}SOCKET_INPUT_0", (-2.10, 0.0, 1.30)),
        create_empty(f"{prefix}SOCKET_OUTPUT_0", (2.05, 0.0, 0.95)),
        create_empty(f"{prefix}BEACON_STATE", (1.15, -0.85, 4.02)),
    ]
    if include_power_socket:
        sockets.append(create_empty(f"{prefix}SOCKET_POWER_0", (0.40, 1.50, 1.25)))
    objs.extend(sockets)

    return {
        "objects": objs,
        "lod0_obj": lod0,
        "lod1_obj": lod1,
        "col_obj": col,
        "lod0_tris": tris0,
        "lod1_tris": tris1,
        "col_tris": tris_col,
        "materials": len(mats),
        "sockets": [s.name for s in sockets],
    }


def build_extractor_objects(state: str = "active", prefix: str = "") -> dict:
    """Build original industrial drill-rig extractor (D-35 Treatment A), <= 4 materials."""
    m_steel = make_material(f"{prefix}Mat_ExtSteel", PALETTE["slate_steel"], metallic=0.75, roughness=0.48)
    m_sage = make_material(f"{prefix}Mat_ExtHull", PALETTE["weathered_sage"], metallic=0.40, roughness=0.58)
    m_amber = make_material(f"{prefix}Mat_ExtAmber", PALETTE["amber_accent"], metallic=0.22, roughness=0.45)
    if state == "fault":
        m_beacon = make_material(
            f"{prefix}Mat_ExtState",
            PALETTE["fault_glow"],
            metallic=0.1,
            roughness=0.25,
            emission_hex=PALETTE["fault_glow"],
            emission_strength=14.0,
        )
    else:
        m_beacon = make_material(
            f"{prefix}Mat_ExtState",
            PALETTE["active_glow"],
            metallic=0.1,
            roughness=0.25,
            emission_hex=PALETTE["active_glow"],
            emission_strength=9.5 if state == "active" else 4.0,
        )
    mats = [m_steel, m_sage, m_amber, m_beacon]

    bm0 = bmesh.new()
    # Heavy octagonal footing base
    add_cylinder(bm0, (0.0, 0.0, 0.22), 1.65, 1.55, 0.44, segments=8, mat_idx=0)
    # 4 A-frame gantry legs angling inward from footing into upper gearbox housing
    leg_offsets = [(-0.98, -0.98, -0.18, 0.18), (0.98, -0.98, -0.18, -0.18), (-0.98, 0.98, 0.18, 0.18), (0.98, 0.98, 0.18, -0.18)]
    for lx, ly, rx, ry in leg_offsets:
        add_box(bm0, (lx, ly, 1.85), (0.24, 0.24, 3.25), mat_idx=0, rot_euler=(rx, ry, 0.0))
    # Mid-level cross-bracing ring
    add_box(bm0, (0.0, -0.92, 1.75), (2.05, 0.14, 0.18), mat_idx=2)
    add_box(bm0, (0.0, 0.92, 1.75), (2.05, 0.14, 0.18), mat_idx=2)
    add_box(bm0, (-0.92, 0.0, 1.75), (0.14, 2.05, 0.18), mat_idx=2)
    add_box(bm0, (0.92, 0.0, 1.75), (0.14, 2.05, 0.18), mat_idx=2)
    # Upper motor gearbox housing
    add_box(bm0, (0.0, 0.0, 3.48), (1.75, 1.75, 0.85), mat_idx=1)
    add_box(bm0, (0.0, 0.0, 3.98), (1.40, 1.40, 0.20), mat_idx=0)
    # Central vertical auger drive column & conical drill head
    add_cylinder(bm0, (0.0, 0.0, 1.95), 0.34, 0.34, 2.55, segments=14, mat_idx=0)
    add_cylinder(bm0, (0.0, 0.0, 0.55), 0.18, 0.58, 0.72, segments=14, mat_idx=2)
    # Auger spiral collars
    for az in (1.05, 1.45, 1.85, 2.25):
        add_cylinder(bm0, (0.0, 0.0, az), 0.44, 0.44, 0.08, segments=12, mat_idx=2)
    # Discharge ore chute (+X)
    add_box(bm0, (1.38, 0.0, 1.32), (1.25, 0.78, 0.46), mat_idx=1, rot_euler=(0.0, math.radians(14), 0.0))
    add_box(bm0, (1.88, 0.0, 1.05), (0.45, 0.66, 0.14), mat_idx=2)
    # Power control box (-Y)
    add_box(bm0, (0.0, -1.02, 2.45), (0.68, 0.30, 0.74), mat_idx=0)
    # Status beacon atop mast
    add_cylinder(bm0, (0.0, 0.0, 4.42), 0.08, 0.08, 0.75, segments=10, mat_idx=0)
    if state == "fault":
        add_box(bm0, (0.0, 0.0, 4.92), (0.74, 0.16, 0.18), mat_idx=3, rot_euler=(0.0, math.radians(45), 0.0))
        add_box(bm0, (0.0, 0.0, 4.92), (0.74, 0.16, 0.18), mat_idx=3, rot_euler=(0.0, math.radians(-45), 0.0))
    else:
        add_box(bm0, (0.0, 0.0, 4.92), (0.42, 0.42, 0.42), mat_idx=3, rot_euler=(0.0, math.radians(45), math.radians(45)))

    lod0, tris0 = create_mesh_object(f"{prefix}LOD0_Extractor", bm0, mats)

    bm1 = bmesh.new()
    add_cylinder(bm1, (0.0, 0.0, 0.22), 1.65, 1.55, 0.44, segments=8, mat_idx=0)
    add_cylinder(bm1, (0.0, 0.0, 1.95), 0.45, 0.45, 2.6, segments=8, mat_idx=0)
    add_box(bm1, (0.0, 0.0, 3.48), (1.75, 1.75, 0.85), mat_idx=1)
    add_box(bm1, (1.38, 0.0, 1.32), (1.25, 0.78, 0.46), mat_idx=1)
    lod1, tris1 = create_mesh_object(f"{prefix}LOD1_Extractor", bm1, mats)

    bm_col = bmesh.new()
    add_box(bm_col, (0.0, 0.0, 2.15), (3.4, 3.2, 4.3), mat_idx=0)
    col, tris_col = create_mesh_object(f"{prefix}COL_Extractor", bm_col, [m_steel])

    sockets = [
        create_empty(f"{prefix}SOCKET_OUTPUT_0", (2.05, 0.0, 1.05)),
        create_empty(f"{prefix}SOCKET_POWER_0", (0.0, -1.20, 2.45)),
        create_empty(f"{prefix}BEACON_STATE", (0.0, 0.0, 4.92)),
    ]
    return {
        "objects": [lod0, lod1, col, *sockets],
        "lod0_obj": lod0,
        "lod1_obj": lod1,
        "col_obj": col,
        "lod0_tris": tris0,
        "lod1_tris": tris1,
        "col_tris": tris_col,
        "materials": len(mats),
        "sockets": [s.name for s in sockets],
    }


def build_workshop_bay_objects(state: str = "active", prefix: str = "") -> dict:
    """Build original modular workshop bay + gantry + workbench (<= 4 materials)."""
    m_concrete = make_material(f"{prefix}Mat_BayConcrete", PALETTE["slate_concrete"], metallic=0.05, roughness=0.82)
    m_steel = make_material(f"{prefix}Mat_BaySteel", PALETTE["slate_steel"], metallic=0.72, roughness=0.50)
    m_amber = make_material(f"{prefix}Mat_BayAmber", PALETTE["amber_accent"], metallic=0.18, roughness=0.48)
    if state == "fault":
        m_lamp = make_material(f"{prefix}Mat_BayLamp", PALETTE["dead_hearth"], metallic=0.2, roughness=0.6)
    elif state == "active":
        m_lamp = make_material(
            f"{prefix}Mat_BayLamp",
            "#FFE4B5",
            metallic=0.1,
            roughness=0.2,
            emission_hex="#FFD59A",
            emission_strength=8.5,
        )
    else:
        m_lamp = make_material(f"{prefix}Mat_BayLamp", "#D8D2C5", metallic=0.1, roughness=0.35)
    mats = [m_concrete, m_steel, m_amber, m_lamp]

    bm0 = bmesh.new()
    # 12m x 7m stepped concrete workshop foundation deck
    add_box(bm0, (0.0, 0.0, 0.18), (12.0, 7.0, 0.36), mat_idx=0)
    # Safety curb edging (offset cleanly on front/back edges, >= 0.04m clear)
    add_box(bm0, (0.0, -3.56, 0.24), (11.8, 0.14, 0.18), mat_idx=2)
    add_box(bm0, (0.0, 3.56, 0.24), (11.8, 0.14, 0.18), mat_idx=2)
    # Clear-span front gantry (corner columns) + 3 rear structural H-columns so front smelter hearth stays unobstructed
    col_positions = [(-5.4, -3.1), (5.4, -3.1), (-5.4, 3.1), (0.0, 3.1), (5.4, 3.1)]
    for cx, cy in col_positions:
        add_box(bm0, (cx, cy, 2.75), (0.34, 0.34, 4.90), mat_idx=1)
        add_box(bm0, (cx, cy, 0.44), (0.58, 0.58, 0.18), mat_idx=2)
    # Overhead gantry longitudinal & transverse I-beams
    for cy in (-3.1, 3.1):
        add_box(bm0, (0.0, cy, 5.15), (11.6, 0.42, 0.38), mat_idx=1)
    for cx in (-5.4, 0.0, 5.4):
        add_box(bm0, (cx, 0.0, 5.38), (0.36, 6.6, 0.32), mat_idx=1)
    # Partial industrial corrugated shelter canopy over rear half (+Y)
    add_box(bm0, (0.0, 1.65, 5.64), (11.8, 3.5, 0.14), mat_idx=1, rot_euler=(math.radians(-6), 0.0, 0.0))
    # Overhead electrical busbar conduit + 3 floodlamp bars
    add_box(bm0, (0.0, 0.25, 4.92), (10.8, 0.16, 0.16), mat_idx=2)
    for lx in (-3.2, 0.0, 3.2):
        add_box(bm0, (lx, 0.25, 4.78), (1.35, 0.28, 0.10), mat_idx=3)
    # Salvaged steel & timber workbench at rear-right
    add_box(bm0, (4.0, 1.8, 0.95), (2.4, 1.0, 0.12), mat_idx=2)
    for wx in (2.95, 5.05):
        for wy in (1.40, 2.20):
            add_box(bm0, (wx, wy, 0.62), (0.12, 0.12, 0.58), mat_idx=1)
    # Conveyor rail spanning extractor -> smelter -> seam exit (+X)
    add_box(bm0, (0.0, -0.35, 0.86), (10.4, 0.72, 0.16), mat_idx=1)
    for rx in range(-5, 6):
        add_box(bm0, (rx * 0.95, -0.35, 0.98), (0.14, 0.60, 0.06), mat_idx=2)

    lod0, tris0 = create_mesh_object(f"{prefix}LOD0_WorkshopBay", bm0, mats)

    bm1 = bmesh.new()
    add_box(bm1, (0.0, 0.0, 0.18), (12.0, 7.0, 0.36), mat_idx=0)
    for cx in (-5.4, 5.4):
        for cy in (-3.1, 3.1):
            add_box(bm1, (cx, cy, 2.75), (0.36, 0.36, 4.90), mat_idx=1)
    add_box(bm1, (0.0, 1.65, 5.64), (11.8, 3.5, 0.14), mat_idx=1)
    lod1, tris1 = create_mesh_object(f"{prefix}LOD1_WorkshopBay", bm1, mats)

    bm_col = bmesh.new()
    add_box(bm_col, (0.0, 0.0, 0.18), (12.0, 7.0, 0.36), mat_idx=0)
    col, tris_col = create_mesh_object(f"{prefix}COL_WorkshopBay", bm_col, [m_concrete])

    sockets = [
        create_empty(f"{prefix}SOCKET_GRID_ANCHOR", (0.0, 0.0, 0.36)),
        create_empty(f"{prefix}SOCKET_POWER_MAIN", (-5.4, 3.1, 4.92)),
        create_empty(f"{prefix}SOCKET_CONDUIT_EAST", (5.8, -0.35, 0.95)),
    ]
    return {
        "objects": [lod0, lod1, col, *sockets],
        "lod0_obj": lod0,
        "lod1_obj": lod1,
        "col_obj": col,
        "lod0_tris": tris0,
        "lod1_tris": tris1,
        "col_tris": tris_col,
        "materials": len(mats),
        "sockets": [s.name for s in sockets],
    }


def build_terrace_environment_objects(prefix: str = "") -> dict:
    """Build stepped industrial frontier terrace + Silent Relay Tower skyline landmark (<= 4 mats)."""
    m_ground = make_material(f"{prefix}Mat_TerraceGround", PALETTE["terrace_ground"], metallic=0.0, roughness=0.92)
    m_basalt = make_material(f"{prefix}Mat_BasaltRock", PALETTE["basalt_rock"], metallic=0.05, roughness=0.88)
    m_steel = make_material(f"{prefix}Mat_RelaySteel", PALETTE["slate_steel"], metallic=0.68, roughness=0.55)
    m_amber = make_material(f"{prefix}Mat_SeamAmber", PALETTE["amber_accent"], metallic=0.25, roughness=0.45)
    mats = [m_ground, m_basalt, m_steel, m_amber]

    bm0 = bmesh.new()
    # Lower flat workshop terrace ground plane (-Z thickness cleanly below y=0)
    add_box(bm0, (0.0, 6.0, -0.50), (64.0, 56.0, 1.0), mat_idx=0)
    # Mid terraced basalt ridge behind workshop (+Y)
    add_box(bm0, (-12.0, 18.0, 1.25), (26.0, 12.0, 2.5), mat_idx=1)
    add_box(bm0, (14.0, 22.0, 1.75), (28.0, 14.0, 3.5), mat_idx=1)
    # High skyline plateau hosting Silent Relay Tower (+Y=28)
    add_box(bm0, (4.0, 29.0, 3.2), (16.0, 10.0, 6.4), mat_idx=1)
    add_box(bm0, (4.0, 29.0, 6.52), (14.5, 8.8, 0.28), mat_idx=0)
    # Unobstructed Silent Relay Tower landmark (rising to z=23.5m)
    tx, ty, tz0 = (4.0, 29.0, 6.66)
    for ox, oy in ((-1.4, -1.4), (1.4, -1.4), (-1.4, 1.4), (1.4, 1.4)):
        add_box(bm0, (tx + ox * 0.72, ty + oy * 0.72, tz0 + 7.5), (0.28, 0.28, 15.2), mat_idx=2, rot_euler=(oy * 0.055, -ox * 0.055, 0.0))
    for level in (3.0, 6.5, 10.0, 13.5):
        span = max(1.1, 2.8 - level * 0.12)
        add_box(bm0, (tx, ty - span * 0.48, tz0 + level), (span, 0.18, 0.22), mat_idx=2)
        add_box(bm0, (tx, ty + span * 0.48, tz0 + level), (span, 0.18, 0.22), mat_idx=2)
        add_box(bm0, (tx - span * 0.48, ty, tz0 + level), (0.18, span, 0.22), mat_idx=2)
        add_box(bm0, (tx + span * 0.48, ty, tz0 + level), (0.18, span, 0.22), mat_idx=2)
    # Relay upper platform + microwave dish + amber tip spire
    add_box(bm0, (tx, ty, tz0 + 15.1), (2.4, 2.4, 0.35), mat_idx=2)
    add_cylinder(bm0, (tx, ty - 1.15, tz0 + 16.0), 1.05, 0.22, 0.55, segments=14, mat_idx=3, rot_euler=(math.radians(78), 0.0, 0.0))
    add_cylinder(bm0, (tx, ty, tz0 + 17.6), 0.14, 0.05, 4.6, segments=10, mat_idx=3)
    # Region seam marker pylons at east edge (+X=9.0 representing R(0,0)<->R(1,0) boundary gateway)
    for py in (-4.2, 4.2):
        add_box(bm0, (9.0, py, 2.2), (0.42, 0.42, 4.4), mat_idx=2)
        add_box(bm0, (9.0, py, 4.55), (0.56, 0.56, 0.35), mat_idx=3)
    add_box(bm0, (9.0, 0.0, 4.25), (0.28, 8.8, 0.28), mat_idx=3)

    lod0, tris0 = create_mesh_object(f"{prefix}LOD0_TerraceEnv", bm0, mats)

    bm1 = bmesh.new()
    add_box(bm1, (0.0, 6.0, -0.50), (64.0, 56.0, 1.0), mat_idx=0)
    add_box(bm1, (4.0, 29.0, 3.2), (16.0, 10.0, 6.4), mat_idx=1)
    add_box(bm1, (4.0, 29.0, 14.5), (2.0, 2.0, 15.6), mat_idx=2)
    lod1, tris1 = create_mesh_object(f"{prefix}LOD1_TerraceEnv", bm1, mats)

    bm_col = bmesh.new()
    add_box(bm_col, (0.0, 6.0, -0.50), (64.0, 56.0, 1.0), mat_idx=0)
    col, tris_col = create_mesh_object(f"{prefix}COL_TerraceGround", bm_col, [m_ground])

    sockets = [
        create_empty(f"{prefix}LANDMARK_RELAY_TOWER", (4.0, 29.0, 23.0)),
        create_empty(f"{prefix}SEAM_MARKER_X256", (9.0, 0.0, 0.0)),
    ]
    return {
        "objects": [lod0, lod1, col, *sockets],
        "lod0_obj": lod0,
        "lod1_obj": lod1,
        "col_obj": col,
        "lod0_tris": tris0,
        "lod1_tris": tris1,
        "col_tris": tris_col,
        "materials": len(mats),
        "sockets": [s.name for s in sockets],
    }


def export_standalone_asset(asset_id: str, category: str, builder_fn) -> dict:
    t0 = time.perf_counter()
    reset_scene()
    info = builder_fn()
    blend_path = SOURCES_DIR / f"{asset_id}.blend"
    glb_path = EXPORTS_DIR / f"{asset_id}.glb"
    bpy.ops.wm.save_as_mainfile(filepath=str(blend_path))
    bpy.ops.export_scene.gltf(
        filepath=str(glb_path),
        export_format="GLB",
        export_apply=True,
        export_extras=True,
    )
    elapsed = round(time.perf_counter() - t0, 3)
    return {
        "asset_id": asset_id,
        "category": category,
        "source_blend": str(blend_path.relative_to(ROOT)),
        "source_blend_sha256": sha256_file(blend_path),
        "export_glb": str(glb_path.relative_to(ROOT)),
        "export_glb_sha256": sha256_file(glb_path),
        "export_glb_bytes": glb_path.stat().st_size,
        "lod0_tris": info["lod0_tris"],
        "lod1_tris": info["lod1_tris"],
        "col_tris": info["col_tris"],
        "material_count": info["materials"],
        "sockets": info["sockets"],
        "build_export_seconds": elapsed,
    }


def export_negative_fixtures() -> list[dict]:
    fixtures = []

    # 1. Missing required SOCKET_POWER_0 fixture
    reset_scene()
    build_smelter_objects(state="active", include_power_socket=False)
    p1 = NEG_DIR / "missing_socket.glb"
    bpy.ops.export_scene.gltf(filepath=str(p1), export_format="GLB", export_apply=True)
    fixtures.append({
        "fixture_id": "missing_socket",
        "path": str(p1.relative_to(ROOT)),
        "sha256": sha256_file(p1),
        "bytes": p1.stat().st_size,
        "expected_failure": "missing_required_socket:SOCKET_POWER_0",
    })

    # 2. Over-budget triangle mesh fixture (> 6000 hero_machine_lod0_max_tris)
    reset_scene()
    mat = make_material("Mat_OverBudget", PALETTE["slate_steel"], metallic=0.6, roughness=0.5)
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=72, v_segments=64, radius=1.8)
    _, tri_count = create_mesh_object("LOD0_OverBudgetMachine", bm, [mat])
    create_empty("SOCKET_POWER_0", (0.0, 0.0, 2.0))
    p2 = NEG_DIR / "over_budget.glb"
    bpy.ops.export_scene.gltf(filepath=str(p2), export_format="GLB", export_apply=True)
    fixtures.append({
        "fixture_id": "over_budget",
        "path": str(p2.relative_to(ROOT)),
        "sha256": sha256_file(p2),
        "bytes": p2.stat().st_size,
        "lod0_tris": tri_count,
        "expected_failure": "triangle_budget_exceeded",
    })
    return fixtures


def configure_cycles(samples: int = 16) -> None:
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = samples
    scene.cycles.seed = 42
    scene.cycles.max_bounces = 4
    scene.cycles.use_denoising = False
    scene.render.resolution_x = 1280
    scene.render.resolution_y = 720
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.view_settings.view_transform = "Standard"
    scene.view_settings.exposure = 0.15


def set_world_sky(rgb: tuple[float, float, float], strength: float) -> None:
    world = bpy.data.worlds.new("WF_World")
    bpy.context.scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes.get("Background")
    bg.inputs["Color"].default_value = (*rgb, 1.0)
    bg.inputs["Strength"].default_value = strength


def add_camera(loc: tuple[float, float, float], target: tuple[float, float, float], lens: float = 34.0) -> None:
    cam_data = bpy.data.cameras.new("MainCam")
    cam_data.lens = lens
    cam_data.clip_end = 250.0
    cam_obj = bpy.data.objects.new("MainCam", cam_data)
    bpy.context.collection.objects.link(cam_obj)
    cam_obj.location = Vector(loc)
    direction = Vector(target) - cam_obj.location
    cam_obj.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()
    bpy.context.scene.camera = cam_obj


def add_light(name: str, ltype: str, loc: tuple[float, float, float], rot_deg: tuple[float, float, float], energy: float, color: tuple[float, float, float], size: float = 1.5) -> None:
    ldata = bpy.data.lights.new(name=name, type=ltype)
    ldata.energy = energy
    ldata.color = color
    if ltype == "AREA":
        ldata.size = size
    elif ltype == "POINT":
        ldata.shadow_soft_size = size
    lobj = bpy.data.objects.new(name, ldata)
    bpy.context.collection.objects.link(lobj)
    lobj.location = loc
    lobj.rotation_euler = tuple(math.radians(a) for a in rot_deg)


def place_asset_group(info: dict, offset: tuple[float, float, float], yaw_deg: float = 0.0) -> None:
    # Hide LOD1 and COL in final render so only LOD0 renders cleanly
    info["lod1_obj"].hide_render = True
    info["col_obj"].hide_render = True
    parent = bpy.data.objects.new(f"Root_{info['lod0_obj'].name}", None)
    bpy.context.collection.objects.link(parent)
    parent.location = offset
    parent.rotation_euler = (0.0, 0.0, math.radians(yaw_deg))
    for obj in info["objects"]:
        obj.parent = parent


def render_diorama(mode: str, out_png: Path) -> dict:
    t0 = time.perf_counter()
    reset_scene()
    configure_cycles(samples=16)

    terrace = build_terrace_environment_objects(prefix="Env_")
    bay = build_workshop_bay_objects(state=mode, prefix="Bay_")
    extractor = build_extractor_objects(state=mode, prefix="Ext_")
    smelter = build_smelter_objects(state=mode, prefix="Sml_")

    place_asset_group(terrace, (0.0, 0.0, 0.0), 0.0)
    place_asset_group(bay, (0.0, 0.0, 0.0), 0.0)
    place_asset_group(extractor, (-3.6, -0.35, 0.36), 0.0)
    place_asset_group(smelter, (1.1, -0.35, 0.36), 0.0)

    if mode == "day":
        set_world_sky((0.38, 0.54, 0.72), 1.15)
        add_light("Sun", "SUN", (10.0, -14.0, 22.0), (48.0, 12.0, 28.0), 3.6, (1.0, 0.94, 0.84))
        add_light("SkyFill", "AREA", (-14.0, -10.0, 12.0), (62.0, 0.0, -40.0), 320.0, (0.72, 0.86, 1.0), size=8.0)
        add_camera(loc=(-12.0, -22.5, 6.8), target=(1.5, 8.0, 8.8), lens=24.0)
    elif mode == "active":
        set_world_sky((0.025, 0.042, 0.068), 0.55)
        add_light("MoonRim", "SUN", (-12.0, 16.0, 18.0), (55.0, 0.0, 145.0), 0.75, (0.62, 0.78, 1.0))
        add_light("BayFloodL", "AREA", (-3.2, 0.25, 4.60), (0.0, 0.0, 0.0), 220.0, (1.0, 0.86, 0.65), size=2.4)
        add_light("BayFloodR", "AREA", (2.6, 0.25, 4.60), (0.0, 0.0, 0.0), 240.0, (1.0, 0.86, 0.65), size=2.4)
        add_light("HearthGlow", "POINT", (1.1, -2.0, 1.55), (0.0, 0.0, 0.0), 160.0, (1.0, 0.62, 0.18), size=0.45)
        add_camera(loc=(-6.2, -10.8, 3.4), target=(0.0, 0.0, 2.2), lens=34.0)
    else:  # fault (power cut)
        set_world_sky((0.014, 0.020, 0.032), 0.32)
        add_light("MoonDim", "SUN", (-12.0, 16.0, 18.0), (55.0, 0.0, 145.0), 0.45, (0.55, 0.70, 0.95))
        # Emergency capacitor fault strobe points on both halted machines
        add_light("FaultStrobeSml", "POINT", (2.25, -1.65, 4.45), (0.0, 0.0, 0.0), 340.0, (1.0, 0.16, 0.06), size=0.35)
        add_light("FaultStrobeExt", "POINT", (-3.6, -1.0, 5.35), (0.0, 0.0, 0.0), 300.0, (1.0, 0.16, 0.06), size=0.35)
        add_camera(loc=(-6.2, -10.8, 3.4), target=(0.0, 0.0, 2.2), lens=34.0)

    bpy.context.scene.render.filepath = str(out_png)
    bpy.ops.render.render(write_still=True)
    elapsed = round(time.perf_counter() - t0, 3)
    return {
        "mode": mode,
        "path": str(out_png.relative_to(ROOT)),
        "sha256": sha256_file(out_png),
        "bytes": out_png.stat().st_size,
        "resolution": [1280, 720],
        "render_seconds": elapsed,
    }


def main() -> None:
    for d in (SOURCES_DIR, EXPORTS_DIR, CAPTURES_DIR, NEG_DIR):
        d.mkdir(parents=True, exist_ok=True)

    t_start = time.perf_counter()
    assets = [
        export_standalone_asset("ref_smelter_t1", "hero_machine", lambda: build_smelter_objects(state="active")),
        export_standalone_asset("ref_extractor_t1", "hero_machine", lambda: build_extractor_objects(state="active")),
        export_standalone_asset("ref_workshop_bay", "modular_structure", lambda: build_workshop_bay_objects(state="active")),
        export_standalone_asset("ref_terrace_environment", "modular_structure", lambda: build_terrace_environment_objects()),
    ]
    neg_fixtures = export_negative_fixtures()
    captures = [
        render_diorama("day", CAPTURES_DIR / "terrace_day.png"),
        render_diorama("active", CAPTURES_DIR / "workshop_active_night.png"),
        render_diorama("fault", CAPTURES_DIR / "workshop_fault_power_cut.png"),
    ]
    total_s = round(time.perf_counter() - t_start, 3)

    telemetry = {
        "schema_version": "1.0",
        "work_package": "WP-503",
        "slice_id": "AP-503-01",
        "tool": f"Blender {bpy.app.version_string}",
        "treatment": "D-35 Treatment A (Abandoned industrial frontier)",
        "original_rights": "100% original procedural 3D meshes and materials; $0 external spend; zero third-party assets",
        "external_spend_usd": 0,
        "total_wall_seconds": total_s,
        "assets": assets,
        "negative_fixtures": neg_fixtures,
        "captures": captures,
    }
    out_path = REF_DIR / "build-telemetry.v1.0.json"
    out_path.write_text(json.dumps(telemetry, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"status": "GENERATED", "total_wall_seconds": total_s, "assets": len(assets), "captures": len(captures)}, indent=2))


if __name__ == "__main__":
    main()
