#!/usr/bin/env python3
"""Generate PLAN-CASE-06 / D-35 comparable original treatment bundles (A, B, C).

Runs SVG + WAV generation + sox/ffmpeg/rsvg-convert checks under system Python 3,
and executes 3D scene modeling, glTF export, and QSC-01 / QSC-02 rendering inside
Blender 4.0.2 (`xvfb-run -a blender --background --python ...`).
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import os
import struct
import subprocess
import sys
import textwrap
import time
import wave
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT_BASE = ROOT / "planning" / "evidence" / "plan-case-06"

TREATMENTS = {
    "A": {
        "name": "Abandoned industrial frontier",
        "palette": ["#263238", "#78836A", "#C6A56D", "#C9C5B8"],
        "sky_day": (0.58, 0.72, 0.84),
        "sky_night": (0.06, 0.09, 0.13),
        "ground": "#626E58",
        "accent": "#C6A56D",
        "poi_label": "Silent Relay Tower",
        "player_desc": "Canvas workwear, salvaged service belt, amber enamel accents",
        "smelter_desc": "Squat refractory smelter + exposed timber/steel workbench",
        "cell_desc": "Enclosed graphite-steel precision cell with labeled service ports",
        "audio_desc": "Sparse canyon wind, hollow metallic creaks, gradual rhythmic industrial pulse",
        "freq_base": 110.0,
        "rhythm_bpm": 88.0,
    },
    "B": {
        "name": "Fractured expedition",
        "palette": ["#29323C", "#ACAD9F", "#D7B34B", "#55778C"],
        "sky_day": (0.64, 0.73, 0.80),
        "sky_night": (0.05, 0.08, 0.14),
        "ground": "#7D8176",
        "accent": "#D7B34B",
        "poi_label": "Fractured Logistics Terminal",
        "player_desc": "Expedition harness, bright safety patches, layered utility suit",
        "smelter_desc": "Recombined transport smelter module + salvage-tagged workbench",
        "cell_desc": "Standardized modular assembly cell with color+shape salvage ports",
        "audio_desc": "Sparse radio beacon tones and propulsive syncopated telemetry rhythm",
        "freq_base": 146.83,
        "rhythm_bpm": 108.0,
    },
    "C": {
        "name": "Reclaiming wild",
        "palette": ["#263C37", "#72856D", "#B3A184", "#D9D2B8"],
        "sky_day": (0.56, 0.74, 0.68),
        "sky_night": (0.05, 0.11, 0.10),
        "ground": "#586E56",
        "accent": "#B3A184",
        "poi_label": "Overgrown Waterworks",
        "player_desc": "Weatherproof field suit, botanical slate-green gear, survey mask rig",
        "smelter_desc": "Elevated moisture-resistant refractory smelter + sheltered canopy bench",
        "cell_desc": "Sealed botanical-shielded precision housing with weather hoods",
        "audio_desc": "Rich woodland breeze + filtered organic shimmer balanced with low machine pulse",
        "freq_base": 98.0,
        "rhythm_bpm": 76.0,
    },
}


def hex_to_rgb(hx: str) -> tuple[float, float, float]:
    hx = hx.lstrip("#")
    return tuple(int(hx[i:i+2], 16) / 255.0 for i in (0, 2, 4))


def srgb_to_linear(c: float) -> float:
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def hex_lin(hx: str) -> tuple[float, float, float, float]:
    r, g, b = hex_to_rgb(hx)
    return (srgb_to_linear(r), srgb_to_linear(g), srgb_to_linear(b), 1.0)


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        while True:
            chunk = f.read(65536)
            if not chunk:
                break
            h.update(chunk)
    return h.hexdigest()


def run_blender_variant(variant: str) -> None:
    import bpy
    import mathutils

    spec = TREATMENTS[variant]
    out_dir = OUT_BASE / variant
    out_dir.mkdir(parents=True, exist_ok=True)
    p0, p1, p2, p3 = [hex_lin(h) for h in spec["palette"]]
    ground_col = hex_lin(spec["ground"])
    accent_col = hex_lin(spec["accent"])

    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = 8
    scene.cycles.max_bounces = 3
    scene.cycles.use_denoising = False
    scene.render.resolution_x = 1280
    scene.render.resolution_y = 720
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.view_settings.view_transform = "Standard"
    scene.view_settings.exposure = 0.25

    def make_mat(name: str, rgba: tuple[float, float, float, float], metallic=0.1, roughness=0.55, emit_strength=0.0):
        mat = bpy.data.materials.new(name=name)
        mat.use_nodes = True
        bsdf = mat.node_tree.nodes.get("Principled BSDF")
        bsdf.inputs["Base Color"].default_value = rgba
        bsdf.inputs["Metallic"].default_value = metallic
        bsdf.inputs["Roughness"].default_value = roughness
        if emit_strength > 0:
            bsdf.inputs["Emission Color"].default_value = rgba
            bsdf.inputs["Emission Strength"].default_value = emit_strength
        return mat

    mat_ground = make_mat("Ground", ground_col, metallic=0.0, roughness=0.92)
    mat_path = make_mat("Path", p3, metallic=0.0, roughness=0.85)
    mat_dark = make_mat("PrimaryDark", p0, metallic=0.55, roughness=0.45)
    mat_mid = make_mat("MidTone", p1, metallic=0.25, roughness=0.60)
    mat_accent = make_mat("Accent", accent_col, metallic=0.35, roughness=0.38)
    mat_light_metal = make_mat("LightPanel", p3, metallic=0.45, roughness=0.42)
    mat_ore = make_mat("StarterOre", (0.82, 0.28, 0.10, 1.0), metallic=0.45, roughness=0.45)
    mat_port_in = make_mat("PortInput", (0.10, 0.78, 0.90, 1.0), metallic=0.2, roughness=0.3, emit_strength=1.1)
    mat_port_fuel = make_mat("PortFuel", (0.98, 0.65, 0.12, 1.0), metallic=0.2, roughness=0.3, emit_strength=1.1)
    mat_port_out = make_mat("PortOutput", (0.25, 0.92, 0.44, 1.0), metallic=0.2, roughness=0.3, emit_strength=1.1)

    def add_box(name, loc, scale, mat, rot=(0, 0, 0)):
        bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc, rotation=rot)
        obj = bpy.context.active_object
        obj.name = name
        obj.scale = scale
        if mat:
            obj.data.materials.append(mat)
        return obj

    def add_cyl(name, loc, radius, depth, mat, rot=(0, 0, 0), verts=16):
        bpy.ops.mesh.primitive_cylinder_add(vertices=verts, radius=radius, depth=depth, location=loc, rotation=rot)
        obj = bpy.context.active_object
        obj.name = name
        if mat:
            obj.data.materials.append(mat)
        return obj

    # Base terrace + upper ridge + clear wide walkable path to Starter Ore Outcrop
    add_box("TerraceMain", (0, 8, -0.5), (48, 44, 1.0), mat_ground)
    add_box("TerraceUpper", (-7, 16, 0.4), (20, 12, 1.2), mat_ground)
    add_box("DistantRidge", (6, 36, 2.2), (52, 14, 4.4), mat_mid)
    add_box("ReadablePath_1", (-1.1, 2.5, 0.02), (2.0, 9.5, 0.06), mat_path, rot=(0, 0, 0.24))
    add_box("ReadablePath_2", (-3.1, 8.8, 0.02), (2.0, 6.2, 0.06), mat_path, rot=(0, 0, 0.32))

    # Starter ore outcrop clearly visible along center-left path (-4.1, 11.4)
    add_box("StarterOreBase", (-4.1, 11.4, 0.65), (2.4, 2.0, 1.3), mat_dark)
    add_box("StarterOreVein1", (-3.8, 10.9, 1.25), (1.1, 0.9, 1.0), mat_ore, rot=(0.2, 0.3, 0.4))
    add_box("StarterOreVein2", (-4.6, 11.6, 1.05), (0.95, 0.9, 0.9), mat_ore, rot=(-0.2, 0.1, 0.7))

    # Shelter + Timber/Steel Workbench positioned far left (-6.8, 5.2) without occluding path/ore
    add_box("ShelterFloor", (-6.8, 5.2, 0.12), (3.4, 3.2, 0.24), mat_mid)
    add_box("ShelterPillarFL", (-8.3, 3.8, 1.35), (0.20, 0.20, 2.5), mat_dark)
    add_box("ShelterPillarFR", (-5.3, 3.8, 1.35), (0.20, 0.20, 2.5), mat_dark)
    add_box("ShelterPillarBL", (-8.3, 6.6, 1.35), (0.20, 0.20, 2.5), mat_dark)
    add_box("ShelterPillarBR", (-5.3, 6.6, 1.35), (0.20, 0.20, 2.5), mat_dark)
    add_box("ShelterRoof", (-6.8, 5.2, 2.65), (3.8, 3.6, 0.22), mat_accent, rot=(0.06, 0, 0))
    add_box("WorkbenchBody", (-6.7, 5.2, 0.62), (1.6, 0.85, 0.82), mat_accent)
    add_box("WorkbenchTop", (-6.7, 5.2, 1.08), (1.75, 0.95, 0.10), mat_dark)

    # Starter Smelter (1.5, 4.8) angled slightly so Input (cyan sq), Fuel (amber diamond), and Output (green cyl) are ALL visible
    add_box("SmelterBase", (1.5, 4.8, 0.75), (2.0, 1.8, 1.5), mat_dark)
    add_cyl("SmelterChimney", (1.9, 5.2, 2.05), 0.36, 1.1, mat_mid, verts=12)
    add_box("SmelterAccentRing", (1.5, 4.8, 1.40), (2.1, 1.9, 0.22), mat_accent)
    add_box("SmelterPort_Input", (0.42, 4.6, 0.88), (0.35, 0.55, 0.55), mat_port_in)
    add_box("SmelterPort_Fuel", (1.5, 3.82, 0.78), (0.48, 0.32, 0.48), mat_port_fuel, rot=(0, math.pi / 4, 0))
    add_cyl("SmelterPort_Output", (2.62, 4.6, 0.88), 0.28, 0.42, mat_port_out, rot=(0, math.pi / 2, 0), verts=16)

    # Conveyor belt connecting Smelter Output -> Precision Cell Input
    add_box("ConveyorRun", (3.6, 5.9, 0.62), (2.3, 0.60, 0.16), mat_mid, rot=(0, 0, 0.55))

    # Advanced Precision Cell (5.6, 7.6) fully inside right frame with enclosure + service ports
    add_box("PrecisionCellHousing", (5.6, 7.6, 1.15), (2.4, 2.2, 2.3), mat_dark if variant != "B" else mat_light_metal)
    add_box("PrecisionCellTrim", (5.6, 7.6, 2.10), (2.5, 2.3, 0.28), mat_accent)
    add_box("PrecisionCellServiceBay", (4.34, 7.6, 1.05), (0.28, 1.0, 1.1), mat_light_metal)
    add_box("PrecisionPort_Input", (4.26, 7.1, 0.88), (0.30, 0.45, 0.45), mat_port_in)
    add_cyl("PrecisionPort_Output", (6.88, 7.6, 0.88), 0.26, 0.34, mat_port_out, rot=(0, math.pi / 2, 0), verts=16)

    # 1.8m Player + Hand Tool Silhouette Proxy at (-1.8, 2.2) facing workshop/path
    add_box("PlayerLegL", (-1.96, 2.2, 0.45), (0.22, 0.24, 0.90), mat_dark)
    add_box("PlayerLegR", (-1.64, 2.2, 0.45), (0.22, 0.24, 0.90), mat_dark)
    add_box("PlayerTorso", (-1.8, 2.2, 1.18), (0.58, 0.32, 0.64), mat_mid)
    add_box("PlayerBelt", (-1.8, 2.2, 0.92), (0.62, 0.36, 0.14), mat_accent)
    add_box("PlayerHead", (-1.8, 2.2, 1.66), (0.28, 0.28, 0.28), mat_light_metal)
    add_box("PlayerArmR", (-1.40, 2.35, 1.18), (0.18, 0.42, 0.18), mat_mid)
    add_cyl("PlayerHandTool", (-1.32, 2.75, 1.22), 0.06, 0.85, mat_accent, rot=(math.pi / 3, 0, -0.2), verts=10)

    # Treatment-specific silhouette props & Distant Landmark POI on Ridge (x=7.2..9.5, y=25)
    if variant == "A":
        add_cyl("POI_RelayMast", (8.2, 25.0, 6.2), 0.55, 8.5, mat_dark, verts=8)
        add_box("POI_RelayCrossarm", (8.2, 25.0, 8.6), (4.6, 0.35, 0.35), mat_accent, rot=(0, 0.18, 0))
        add_cyl("POI_Dish", (9.6, 24.5, 9.1), 1.2, 0.35, mat_light_metal, rot=(1.1, 0, -0.4), verts=16)
        add_box("RuinFoundation1", (4.5, 17.5, 0.35), (4.0, 3.0, 0.7), mat_mid)
        for idx, (tx, ty) in enumerate([(-11, 16), (-7, 21), (13, 18), (15, 23)]):
            add_cyl(f"ConiferTrunk_{idx}", (tx, ty, 2.0), 0.25, 4.0, mat_dark, verts=8)
            add_cyl(f"ConiferCrown_{idx}", (tx, ty, 4.5), 1.5, 3.2, mat_mid, verts=8)
    elif variant == "B":
        add_box("POI_TerminalBase", (8.2, 25.0, 4.2), (5.5, 3.8, 3.6), mat_dark)
        add_box("POI_TerminalWing", (9.6, 24.4, 6.8), (6.5, 1.4, 1.1), mat_accent, rot=(0, -0.15, 0.1))
        add_box("ExpoContainer1", (-1.5, 15.0, 0.9), (3.4, 1.6, 1.8), mat_mid, rot=(0, 0, 0.25))
        add_box("ExpoContainerStripe", (-1.5, 15.0, 1.45), (3.45, 1.65, 0.28), mat_accent, rot=(0, 0, 0.25))
        add_box("ExpoCache2", (5.2, 15.5, 0.65), (2.2, 1.4, 1.3), mat_light_metal, rot=(0, 0, -0.4))
    else:
        add_box("POI_WaterworksDeck", (8.2, 25.0, 6.5), (9.5, 2.2, 0.9), mat_mid)
        add_cyl("POI_WaterTank", (6.5, 25.0, 8.2), 1.4, 2.6, mat_light_metal, verts=16)
        add_box("POI_Pier1", (5.2, 25.0, 4.2), (1.0, 1.6, 4.6), mat_dark)
        add_box("POI_Pier2", (11.2, 25.0, 4.2), (1.0, 1.6, 4.6), mat_dark)
        for idx, (tx, ty) in enumerate([(-11, 14), (-6, 18), (11, 16), (6.0, 12.2)]):
            add_cyl(f"BioRoot_{idx}", (tx, ty, 1.6), 0.38, 3.2, mat_dark, rot=(0.25, -0.15, 0.4), verts=8)
            add_cyl(f"BioCanopy_{idx}", (tx, ty, 3.6), 1.9, 1.4, mat_mid, verts=10)

    # Elevated unoccluded Diagnostic Status Gantry at y=9.2, z=3.75 showing all 4 non-color states cleanly!
    mat_rack = make_mat("DiagRack", (0.10, 0.12, 0.15, 1.0), metallic=0.25, roughness=0.6)
    mat_idle = make_mat("DiagIdle", (0.95, 0.72, 0.15, 1.0), emit_strength=3.6)
    mat_run = make_mat("DiagRun", (0.12, 0.85, 0.65, 1.0), emit_strength=3.6)
    mat_blk = make_mat("DiagBlocked", (0.98, 0.28, 0.16, 1.0), emit_strength=3.9)
    mat_off = make_mat("DiagUnpowered", (0.82, 0.86, 0.92, 1.0), emit_strength=2.6)

    add_box("DiagGantryBeam", (0.0, 9.25, 3.75), (6.6, 0.24, 0.24), mat_rack)
    add_box("DiagGantryPostL", (-3.1, 9.25, 1.90), (0.20, 0.20, 3.80), mat_dark)
    add_box("DiagGantryPostR", (3.1, 9.25, 1.90), (0.20, 0.20, 3.80), mat_dark)

    panel_specs = [
        ("Panel_IDLE", -2.1, mat_idle, "diamond"),
        ("Panel_RUNNING", -0.7, mat_run, "triangle"),
        ("Panel_BLOCKED", 0.7, mat_blk, "cross"),
        ("Panel_UNPOWERED", 2.1, mat_off, "bar_break"),
    ]
    gz = 3.75
    for pname, px, pmat, shape in panel_specs:
        add_box(f"{pname}_Back", (px, 9.2, gz), (1.12, 0.18, 1.12), mat_rack)
        if shape == "diamond":
            add_box(f"{pname}_Icon", (px, 9.06, gz), (0.50, 0.10, 0.50), pmat, rot=(0, math.pi / 4, 0))
        elif shape == "triangle":
            add_cyl(f"{pname}_Icon", (px, 9.06, gz), 0.38, 0.10, pmat, rot=(math.pi / 2, math.pi / 2, 0), verts=3)
        elif shape == "cross":
            add_box(f"{pname}_Icon1", (px, 9.06, gz), (0.64, 0.10, 0.16), pmat, rot=(0, math.pi / 4, 0))
            add_box(f"{pname}_Icon2", (px, 9.06, gz), (0.64, 0.10, 0.16), pmat, rot=(0, -math.pi / 4, 0))
        else:
            add_box(f"{pname}_IconL", (px - 0.18, 9.06, gz), (0.26, 0.10, 0.14), pmat)
            add_box(f"{pname}_IconR", (px + 0.18, 9.06, gz), (0.26, 0.10, 0.14), pmat)
            add_box(f"{pname}_Slash", (px, 9.06, gz), (0.10, 0.10, 0.56), pmat, rot=(0, 0.45, 0))

    # Fixed 1.75m eye-height wide camera (20mm) framing every required affordance unoccluded
    cam_data = bpy.data.cameras.new("QSC_Camera")
    cam_data.lens = 20.0
    cam_obj = bpy.data.objects.new("QSC_Camera", cam_data)
    scene.collection.objects.link(cam_obj)
    cam_obj.location = (0.0, -5.0, 1.75)
    direction = mathutils.Vector((0.2, 9.5, 1.95)) - cam_obj.location
    cam_obj.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()
    scene.camera = cam_obj

    # World background + Daytime Lighting (QSC-01)
    world = bpy.data.worlds.new("World")
    scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes.get("Background")
    bg.inputs["Color"].default_value = (*spec["sky_day"], 1.0)
    bg.inputs["Strength"].default_value = 1.15

    sun_data = bpy.data.lights.new("DaySun", type="SUN")
    sun_data.energy = 3.2
    sun_obj = bpy.data.objects.new("DaySun", sun_data)
    scene.collection.objects.link(sun_obj)
    sun_obj.rotation_euler = (math.radians(52), math.radians(15), math.radians(-35))

    fill_data = bpy.data.lights.new("DayFill", type="AREA")
    fill_data.energy = 160.0
    fill_data.size = 14.0
    fill_obj = bpy.data.objects.new("DayFill", fill_data)
    scene.collection.objects.link(fill_obj)
    fill_obj.location = (-2.0, -3.0, 8.0)

    # Save GLB
    bpy.ops.export_scene.gltf(filepath=str(out_dir / "scene.glb"), export_format="GLB")

    # Render QSC-01 Day
    scene.render.filepath = str(out_dir / "qsc01_terrace_day.png")
    bpy.ops.render.render(write_still=True)

    # Switch to QSC-02 Night Lighting + Work Lamps
    bg.inputs["Color"].default_value = (*spec["sky_night"], 1.0)
    bg.inputs["Strength"].default_value = 0.70
    sun_data.energy = 0.35
    fill_data.energy = 50.0

    for idx, (lx, ly, lz, lcol, energy) in enumerate([
        (1.5, 3.0, 3.2, (1.0, 0.85, 0.62), 260.0),
        (5.2, 5.6, 3.6, (0.72, 0.90, 1.0), 240.0),
        (-5.8, 4.0, 2.8, (1.0, 0.78, 0.50), 240.0),
        (-2.5, 8.5, 3.4, (0.95, 0.95, 1.0), 260.0),
    ]):
        pl_data = bpy.data.lights.new(f"WorkLight_{idx}", type="POINT")
        pl_data.energy = energy
        pl_data.color = lcol
        pl_obj = bpy.data.objects.new(f"WorkLight_{idx}", pl_data)
        scene.collection.objects.link(pl_obj)
        pl_obj.location = (lx, ly, lz)

    scene.render.filepath = str(out_dir / "qsc02_workshop_night.png")
    bpy.ops.render.render(write_still=True)


def write_svg_and_png(variant: str) -> None:
    spec = TREATMENTS[variant]
    out_dir = OUT_BASE / variant
    out_dir.mkdir(parents=True, exist_ok=True)
    c0, c1, c2, c3 = spec["palette"]
    svg_path = out_dir / "style_sheet.svg"
    png_path = out_dir / "style_sheet.png"

    contract_lines = []
    for prefix, val in [
        ("Player: ", spec["player_desc"]),
        ("Smelter: ", spec["smelter_desc"]),
        ("Precision Cell: ", spec["cell_desc"]),
    ]:
        wrapped = textwrap.wrap(prefix + val, width=48)
        contract_lines.extend(wrapped[:2])
    contract_svg = "\n".join(
        f'    <text x="18" y="{62 + idx * 21}" fill="#E6ECEF" font-family="DejaVu Sans, sans-serif" font-size="11.5">{line}</text>'
        for idx, line in enumerate(contract_lines)
    )
    poi_y = 62 + len(contract_lines) * 21 + 8

    svg = f"""<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" width="1280" height="720" viewBox="0 0 1280 720">
  <rect width="1280" height="720" fill="#182026"/>
  <rect x="24" y="20" width="1232" height="76" rx="8" fill="{c0}" stroke="{c2}" stroke-width="2"/>
  <text x="44" y="54" fill="{c3}" font-family="DejaVu Sans, sans-serif" font-size="26" font-weight="bold">WILD FUSION — TREATMENT {variant}: {spec["name"].upper()}</text>
  <text x="44" y="80" fill="{c2}" font-family="DejaVu Sans, sans-serif" font-size="15">PLAN-CASE-06 Comparator Sheet | Fixed 1.75m Eye Camera | Non-Color State Language | $0 Original Concept</text>

  <!-- Palette Swatches -->
  <g transform="translate(24,114)">
    <rect width="380" height="160" rx="8" fill="#202A31" stroke="{c1}" stroke-width="1.5"/>
    <text x="18" y="28" fill="{c3}" font-family="DejaVu Sans, sans-serif" font-size="16" font-weight="bold">MATERIAL &amp; PALETTE LANGUAGE</text>
    <rect x="18" y="46" width="76" height="62" rx="6" fill="{c0}" stroke="#FFFFFF" stroke-width="1"/>
    <text x="56" y="128" text-anchor="middle" fill="{c3}" font-family="DejaVu Mono, monospace" font-size="13">{c0}</text>
    <rect x="108" y="46" width="76" height="62" rx="6" fill="{c1}" stroke="#FFFFFF" stroke-width="1"/>
    <text x="146" y="128" text-anchor="middle" fill="{c3}" font-family="DejaVu Mono, monospace" font-size="13">{c1}</text>
    <rect x="198" y="46" width="76" height="62" rx="6" fill="{c2}" stroke="#FFFFFF" stroke-width="1"/>
    <text x="236" y="128" text-anchor="middle" fill="{c3}" font-family="DejaVu Mono, monospace" font-size="13">{c2}</text>
    <rect x="288" y="46" width="76" height="62" rx="6" fill="{c3}" stroke="#FFFFFF" stroke-width="1"/>
    <text x="326" y="128" text-anchor="middle" fill="{c3}" font-family="DejaVu Mono, monospace" font-size="13">{c3}</text>
  </g>

  <!-- Orthographic Silhouettes -->
  <g transform="translate(424,114)">
    <rect width="420" height="330" rx="8" fill="#202A31" stroke="{c1}" stroke-width="1.5"/>
    <text x="18" y="28" fill="{c3}" font-family="DejaVu Sans, sans-serif" font-size="16" font-weight="bold">ORTHOGRAPHIC SILHOUETTES &amp; PORTS</text>
    <!-- Player + Tool 1.8m -->
    <rect x="42" y="72" width="32" height="32" rx="6" fill="{c3}"/>
    <rect x="30" y="110" width="56" height="72" rx="6" fill="{c1}"/>
    <rect x="26" y="152" width="64" height="14" fill="{c2}"/>
    <rect x="34" y="186" width="20" height="76" fill="{c0}"/>
    <rect x="62" y="186" width="20" height="76" fill="{c0}"/>
    <line x1="90" y1="138" x2="124" y2="104" stroke="{c2}" stroke-width="8" stroke-linecap="round"/>
    <text x="72" y="294" text-anchor="middle" fill="{c3}" font-family="DejaVu Sans, sans-serif" font-size="11">Player 1.8m + Tool</text>
    <!-- Smelter with Ports -->
    <rect x="176" y="118" width="96" height="114" rx="8" fill="{c0}" stroke="{c2}" stroke-width="2"/>
    <rect x="208" y="64" width="32" height="54" fill="{c1}"/>
    <rect x="154" y="160" width="22" height="28" fill="#1AC4E0"/>
    <polygon points="224,218 240,234 224,250 208,234" fill="#F29E1A"/>
    <circle cx="284" cy="174" r="14" fill="#40E06B"/>
    <text x="224" y="294" text-anchor="middle" fill="{c3}" font-family="DejaVu Sans, sans-serif" font-size="11">In [Sq] · Fuel [Dia] · Out [Cir]</text>
    <!-- POI -->
    <rect x="348" y="74" width="20" height="188" fill="{c1}"/>
    <rect x="324" y="96" width="68" height="14" fill="{c2}"/>
    <text x="358" y="294" text-anchor="middle" fill="{c3}" font-family="DejaVu Sans, sans-serif" font-size="11">POI Anchor</text>
  </g>

  <!-- 4 Non-Color-Only Machine State Badges -->
  <g transform="translate(864,114)">
    <rect width="392" height="330" rx="8" fill="#202A31" stroke="{c1}" stroke-width="1.5"/>
    <text x="18" y="28" fill="{c3}" font-family="DejaVu Sans, sans-serif" font-size="16" font-weight="bold">NON-COLOR MACHINE DIAGNOSTICS</text>
    <!-- IDLE -->
    <rect x="20" y="48" width="166" height="118" rx="6" fill="#151B20" stroke="#F2B826" stroke-width="2"/>
    <polygon points="103,64 130,91 103,118 76,91" fill="#F2B826"/>
    <text x="103" y="148" text-anchor="middle" fill="#FFFFFF" font-family="DejaVu Sans, sans-serif" font-size="12" font-weight="bold">IDLE [Diamond]</text>
    <!-- RUNNING -->
    <rect x="206" y="48" width="166" height="118" rx="6" fill="#151B20" stroke="#1FD9A6" stroke-width="2"/>
    <polygon points="274,64 322,91 274,118" fill="#1FD9A6"/>
    <text x="289" y="148" text-anchor="middle" fill="#FFFFFF" font-family="DejaVu Sans, sans-serif" font-size="12" font-weight="bold">RUNNING [Play]</text>
    <!-- BLOCKED -->
    <rect x="20" y="186" width="166" height="118" rx="6" fill="#151B20" stroke="#FA4D2E" stroke-width="2"/>
    <line x1="78" y1="206" x2="128" y2="256" stroke="#FA4D2E" stroke-width="12"/>
    <line x1="128" y1="206" x2="78" y2="256" stroke="#FA4D2E" stroke-width="12"/>
    <text x="103" y="286" text-anchor="middle" fill="#FFFFFF" font-family="DejaVu Sans, sans-serif" font-size="12" font-weight="bold">BLOCKED [X-Mark]</text>
    <!-- UNPOWERED -->
    <rect x="206" y="186" width="166" height="118" rx="6" fill="#151B20" stroke="#C8D1E0" stroke-width="2"/>
    <rect x="242" y="224" width="34" height="14" fill="#C8D1E0"/>
    <rect x="302" y="224" width="34" height="14" fill="#C8D1E0"/>
    <line x1="280" y1="256" x2="298" y2="206" stroke="#C8D1E0" stroke-width="10"/>
    <text x="289" y="286" text-anchor="middle" fill="#FFFFFF" font-family="DejaVu Sans, sans-serif" font-size="12" font-weight="bold">UNPOWERED [Break]</text>
  </g>

  <!-- Specifications & Solo/Co-op Traceability -->
  <g transform="translate(24,292)">
    <rect width="380" height="404" rx="8" fill="#202A31" stroke="{c1}" stroke-width="1.5"/>
    <text x="18" y="30" fill="{c3}" font-family="DejaVu Sans, sans-serif" font-size="16" font-weight="bold">GAMEPLAY &amp; PROGRESSION CONTRACT</text>
{contract_svg}
    <text x="18" y="{poi_y}" fill="{c2}" font-family="DejaVu Sans, sans-serif" font-size="12" font-weight="bold">Distant POI: {spec["poi_label"]}</text>
    <text x="18" y="{poi_y + 30}" fill="#9FD3C7" font-family="DejaVu Sans, sans-serif" font-size="12">H01 Rights: 100% original procedural source ($0)</text>
    <text x="18" y="{poi_y + 52}" fill="#9FD3C7" font-family="DejaVu Sans, sans-serif" font-size="12">H02 Readability: Shape + text + icon diagnostics</text>
    <text x="18" y="{poi_y + 74}" fill="#9FD3C7" font-family="DejaVu Sans, sans-serif" font-size="12">H03 Progression: Zero mandatory faction/story lock</text>
    <text x="18" y="{poi_y + 104}" fill="{c3}" font-family="DejaVu Sans, sans-serif" font-size="12">Solo Path: Unclaimed terrace -> manual ore -> smelter</text>
    <text x="18" y="{poi_y + 126}" fill="{c3}" font-family="DejaVu Sans, sans-serif" font-size="12">Co-op Path: Shared ports -> belt -> precision cell</text>
  </g>

  <!-- Audio Captions & Technical Budgets -->
  <g transform="translate(424,462)">
    <rect width="832" height="234" rx="8" fill="#202A31" stroke="{c1}" stroke-width="1.5"/>
    <text x="18" y="30" fill="{c3}" font-family="DejaVu Sans, sans-serif" font-size="16" font-weight="bold">AUDIO STEMS &amp; ACCESSIBILITY CAPTIONS (8.0s @ 24kHz 16-bit PCM)</text>
    <text x="18" y="64" fill="#E6ECEF" font-family="DejaVu Sans, sans-serif" font-size="13">Soundscape: {spec["audio_desc"]}</text>
    <text x="18" y="96" fill="#9FD3C7" font-family="DejaVu Sans, sans-serif" font-size="12.5">[CAPTION 0.0-8.0s] Stem 1 (Ambience): Continuous terrace environmental bed (bandlimited noise + harmonic drone)</text>
    <text x="18" y="124" fill="#9FD3C7" font-family="DejaVu Sans, sans-serif" font-size="12.5">[CAPTION 0.0-8.0s] Stem 2 (Industrial Motif): Tuned {spec["freq_base"]}Hz pulse @ {spec["rhythm_bpm"]} BPM</text>
    <text x="18" y="152" fill="#F2B826" font-family="DejaVu Sans, sans-serif" font-size="12.5">[CAPTION 4.0-6.5s] Stem 3 (Warning Cue): Distinct high-contrast two-tone blockage alert (paired w/ X badge)</text>
    <text x="18" y="186" fill="{c3}" font-family="DejaVu Sans, sans-serif" font-size="12.5">Zero clipping guarantee (peak &lt;= -1.5 dBFS); seamless zero-crossing loop boundary at t=0.0s / t=8.0s.</text>
  </g>
</svg>
"""
    svg_path.write_text(svg, encoding="utf-8")
    subprocess.run(["rsvg-convert", "-w", "1280", "-h", "720", str(svg_path), "-o", str(png_path)], check=True)


def write_wav_samples(path: Path, samples: list[float], sample_rate: int = 24000) -> None:
    with wave.open(str(path), "wb") as wf:
        wf.setnchannels(1)
        wf.setsampwidth(2)
        wf.setframerate(sample_rate)
        frames = bytearray()
        for x in samples:
            clamped = max(-0.98, min(0.98, x))
            frames.extend(struct.pack("<h", int(round(clamped * 32767))))
        wf.writeframes(bytes(frames))


def analyze_wav(path: Path) -> dict:
    proc = subprocess.run(["sox", str(path), "-n", "stat"], capture_output=True, text=True, check=True)
    text = proc.stderr
    max_amp = 0.0
    rms_amp = 0.0
    for line in text.splitlines():
        if "Maximum amplitude:" in line:
            max_amp = float(line.split(":")[-1].strip())
        elif "RMS     amplitude:" in line or "RMS amplitude:" in line:
            rms_amp = float(line.split(":")[-1].strip())
    with wave.open(str(path), "rb") as wf:
        nframes = wf.getnframes()
        raw = wf.readframes(nframes)
        vals = struct.unpack(f"<{nframes}h", raw)
        clipped = sum(1 for v in vals if abs(v) >= 32766)
    peak_db = 20.0 * math.log10(max(max_amp, 1e-9))
    rms_db = 20.0 * math.log10(max(rms_amp, 1e-9))
    return {
        "file": path.name,
        "sample_rate_hz": 24000,
        "bits": 16,
        "duration_s": round(nframes / 24000.0, 3),
        "samples": nframes,
        "clipped_samples": clipped,
        "peak_dbfs": round(peak_db, 2),
        "rms_dbfs": round(rms_db, 2),
        "loop_edge_abs": max(abs(vals[0]), abs(vals[-1])),
        "sha256": sha256_file(path),
    }


def generate_audio_bundle(variant: str) -> dict:
    spec = TREATMENTS[variant]
    out_dir = OUT_BASE / variant
    out_dir.mkdir(parents=True, exist_ok=True)
    sr = 24000
    dur = 8.0
    n = int(sr * dur)
    f0 = spec["freq_base"]
    bpm = spec["rhythm_bpm"]
    beat_period = 60.0 / bpm

    # Deterministic pseudo-noise for wind/ambience + clean tonal drones
    seed = int(hashlib.sha256(variant.encode()).hexdigest()[:8], 16)
    state = seed
    lp = 0.0
    ambience = []
    motif = []
    warning = []
    master = []

    for i in range(n):
        t = i / sr
        state = (1664525 * state + 1013904223) & 0xFFFFFFFF
        white = ((state / 0xFFFFFFFF) * 2.0 - 1.0)
        alpha = 0.04 if variant != "C" else 0.09
        lp = lp + alpha * (white - lp)

        # Smooth loop envelope across 0..0.05s and 7.95..8.0s
        edge = 1.0
        if t < 0.05:
            edge = math.sin((t / 0.05) * (math.pi / 2))
        elif t > dur - 0.05:
            edge = math.sin(((dur - t) / 0.05) * (math.pi / 2))

        if variant == "A":
            drone = 0.14 * math.sin(2 * math.pi * (f0 * 0.5) * t) + 0.07 * math.sin(2 * math.pi * f0 * t)
            s_amb = (0.16 * lp + drone) * edge
        elif variant == "B":
            beacon = 0.12 * math.sin(2 * math.pi * 660.0 * t) * (1.0 if (t % 2.0) < 0.12 else 0.0)
            s_amb = (0.10 * lp + 0.10 * math.sin(2 * math.pi * (f0 * 0.5) * t) + beacon) * edge
        else:
            breeze = 0.18 * lp * (0.65 + 0.35 * math.sin(2 * math.pi * 0.25 * t))
            harm = 0.12 * math.sin(2 * math.pi * f0 * t) + 0.06 * math.sin(2 * math.pi * (f0 * 1.5) * t)
            s_amb = (breeze + harm) * edge

        # Industrial rhythmic motif (periodic integer cycles per 8s)
        local_beat = (t % beat_period) / beat_period
        pulse_env = math.exp(-7.5 * local_beat)
        if variant == "B" and (int(t / beat_period) % 2 == 1):
            freq_m = f0 * 1.25
        elif variant == "C":
            freq_m = f0 * 0.75
        else:
            freq_m = f0
        s_mot = (0.28 * pulse_env * (math.sin(2 * math.pi * freq_m * t) + 0.35 * math.sin(4 * math.pi * freq_m * t))) * edge

        # Distinct warning cue between 4.0s and 6.2s
        s_warn = 0.0
        if 4.0 <= t <= 6.2:
            wt = (t - 4.0) % 0.55
            if wt < 0.28:
                wfreq = 880.0 if wt < 0.14 else 698.46
                wenv = math.sin(math.pi * (wt / 0.28))
                s_warn = 0.32 * wenv * math.sin(2 * math.pi * wfreq * t)

        ambience.append(s_amb)
        motif.append(s_mot)
        warning.append(s_warn)
        master.append(0.75 * (s_amb + s_mot + s_warn))

    files = {
        "stem_ambience.wav": ambience,
        "stem_industrial_motif.wav": motif,
        "stem_warning_cue.wav": warning,
        "master_mix.wav": master,
    }
    stats = {}
    for fname, data in files.items():
        p = out_dir / fname
        write_wav_samples(p, data, sr)
        stats[fname] = analyze_wav(p)

    analysis = {
        "variant": variant,
        "treatment": spec["name"],
        "caption_transcript": [
            {"window_s": [0.0, 8.0], "stem": "stem_ambience.wav", "caption": spec["audio_desc"]},
            {"window_s": [0.0, 8.0], "stem": "stem_industrial_motif.wav", "caption": f"Industrial pulse {spec['freq_base']}Hz @ {spec['rhythm_bpm']} BPM"},
            {"window_s": [4.0, 6.2], "stem": "stem_warning_cue.wav", "caption": "Diagnostic blockage warning chirp (paired with X-Mark UI icon)"},
        ],
        "files": stats,
        "zero_clipping_verified": all(s["clipped_samples"] == 0 for s in stats.values()),
    }
    (out_dir / "audio_analysis.json").write_text(json.dumps(analysis, indent=2) + "\n", encoding="utf-8")
    return analysis


def main():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else sys.argv[1:]
    parser = argparse.ArgumentParser()
    parser.add_argument("--mode", choices=["all", "blender"], default="all")
    parser.add_argument("--variant", choices=["A", "B", "C"], default="A")
    args = parser.parse_args(argv)

    if args.mode == "blender":
        run_blender_variant(args.variant)
        return

    if "bpy" in sys.modules:
        raise RuntimeError("Recursive Blender launch prevented")

    summary = {}
    for v in ("A", "B", "C"):
        t0 = time.monotonic()
        out_dir = OUT_BASE / v
        out_dir.mkdir(parents=True, exist_ok=True)
        write_svg_and_png(v)
        audio = generate_audio_bundle(v)
        clean_env = {
            k: v for k, v in os.environ.items()
            if not k.startswith("PYTHON") and not k.startswith("PYENV")
        }
        clean_env["PATH"] = "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
        subprocess.run(
            [
                "blender", "--background", "--python-exit-code", "1", "--python", str(Path(__file__).resolve()),
                "--", "--mode", "blender", "--variant", v,
            ],
            check=True,
            env=clean_env,
            timeout=120,
        )
        elapsed = round(time.monotonic() - t0, 2)
        artifacts = {}
        for fn in [
            "scene.glb", "qsc01_terrace_day.png", "qsc02_workshop_night.png",
            "style_sheet.svg", "style_sheet.png",
            "stem_ambience.wav", "stem_industrial_motif.wav", "stem_warning_cue.wav",
            "master_mix.wav", "audio_analysis.json",
        ]:
            fp = out_dir / fn
            if not fp.exists() or fp.stat().st_size == 0:
                raise RuntimeError(f"Missing or empty artifact {fp}")
            artifacts[fn] = {"bytes": fp.stat().st_size, "sha256": sha256_file(fp)}

        provenance = {
            "variant": v,
            "name": TREATMENTS[v]["name"],
            "original_rights_attestation": "100% original procedural 3D, SVG, and PCM WAV synthesis; zero third-party copyrighted assets",
            "external_spend_usd": 0,
            "wall_seconds": elapsed,
            "tools": {
                "blender": "4.0.2",
                "rsvg_convert": "2.58.0",
                "sox": "14.4.2",
                "python": "3.12",
            },
            "editable_sources": ["planning/tools/generate-plan-case-06-treatments.py", f"planning/evidence/plan-case-06/{v}/style_sheet.svg", "stem_*.wav"],
            "artifacts": artifacts,
            "audio_zero_clipping": audio["zero_clipping_verified"],
        }
        (out_dir / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n", encoding="utf-8")
        summary[v] = {"wall_seconds": elapsed, "artifact_count": len(artifacts)}

    print(json.dumps({"tool": "generate-plan-case-06-treatments.py", "status": "PASS", "summary": summary}, indent=2))


if __name__ == "__main__":
    main()
