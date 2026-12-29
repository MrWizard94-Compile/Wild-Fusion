#!/usr/bin/env python3
"""Wild Fusion — Milestone M7 (WP-M7-ART)
Original $0 Blender 5.3.1 procedural 3D, icon, PBR texture, VFX & hazard asset production pipeline
covering all 117 WP-M7-ART bundles and all 652 exact canonical deliverable slots
(D-35 Treatment A, D-33 M5_REFERENCE_BUDGET_v1.0):
  - 27 item icons (81 slots): distinct SVG source + 256px RGBA PNG + 64px/32px variants
  - 22 M7 machines (198 slots: .01-.07, .09, .10; skipping .08 owned by WP-M7-AUDIO)
  - 22 M7 structures (154 slots: .01-.07)
  - 2 M7 vehicles (14 slots: .01-.05, .07, .08; skipping .06 owned by WP-M7-AUDIO; vertical tyres)
  - 4 biomes + 8 deposits + 5 POIs + 4 fauna + 9 equipment (149 slots; sample_canister .03 = l10n/status mapping)
  - 10 hazards + 4 VFX bundles (56 slots): 14 distinct non-color SVGs + runtime FX + reduced-motion fallback + contact sheet
  - 4 real Cycles 1280x720 kit-sheet renders + 1 hazard/VFX 1280x720 contact sheet
  - 2 negative-control GLB fixtures (missing_socket.glb, over_budget.glb)

All generated text/JSON/SVG files enforce LF (newline='\\n') for cross-OS Git SHA-256 stability.

Usage:
  "C:\\Program Files\\Blender Foundation\\Blender 5.3\\blender.exe" --background --python assets/M7/scripts/build_m7_art_kit.py
"""
from __future__ import annotations

import hashlib
import json
import math
import struct
import time
import zlib
from pathlib import Path

import bpy
import bmesh
from mathutils import Matrix, Vector

ROOT = Path(__file__).resolve().parents[3]
ART_M7 = ROOT / "assets" / "M7"

PALETTE = {
    "slate_steel": "#3E4B52",
    "weathered_sage": "#566B60",
    "amber_accent": "#D99B38",
    "active_glow": "#3CD39E",
    "terrace_ground": "#4A5247",
    "slate_concrete": "#7F898E",
    "timber_brown": "#7B5B3E",
    "basalt_rock": "#52585E",
    "copper_ore": "#B86B43",
    "iron_ore": "#6B7682",
    "coal_dark": "#262B30",
    "water_blue": "#3688B8",
    "silica_sand": "#D4C69C",
    "sulfur_yellow": "#D4C844",
    "crude_oil": "#1E2226",
    "biomass_green": "#4A8C4E",
    "bauxite_red": "#A84E3C",
    "rare_earth": "#7A58B2",
    "hazard_red": "#D94436",
    "hazard_orange": "#E0822D",
    "fauna_ochre": "#8E7A56",
}

# 27 visually distinct color pairs for the 27 M7 item icon bundles
ITEM_COLOR_PAIRS = [
    ("#3688B8", "#3CD39E"), ("#D4C69C", "#D99B38"), ("#A8B0B5", "#566B60"),
    ("#D4C844", "#E0822D"), ("#2C343A", "#D99B38"), ("#4A8C4E", "#8AD474"),
    ("#A84E3C", "#E89B7C"), ("#7A58B2", "#C4A6F2"), ("#788692", "#D99B38"),
    ("#63707A", "#3CD39E"), ("#8C6746", "#D4C69C"), ("#C77448", "#F0C088"),
    ("#9AA3A8", "#3688B8"), ("#3B434A", "#E0822D"), ("#508A68", "#D4C844"),
    ("#B85F3C", "#F2A866"), ("#6E8FA3", "#B5E2FA"), ("#9368C4", "#3CD39E"),
    ("#8B9499", "#D4C69C"), ("#3E3342", "#D94436"), ("#A67D4B", "#3CD39E"),
    ("#C98A3E", "#3688B8"), ("#4B7A8C", "#D99B38"), ("#5C6D78", "#E0822D"),
    ("#4687A8", "#D4C69C"), ("#3E9C7B", "#D4C844"), ("#8F5C9E", "#F2B866"),
]

HAZARD_VFX_SILHOUETTES = [
    "triangle_flame",
    "wave_heat",
    "droplet_acid",
    "cloud_toxic",
    "bolt_storm",
    "diamond_cold",
    "burst_spores",
    "cracks_quake",
    "vent_geyser",
    "bars_radiation",
    "rings_fluid",
    "rings_research",
    "chevrons_weather",
    "star_hazard",
]


class RgbaCanvas:
    def __init__(self, width: int, height: int, bg: tuple[int, int, int, int]):
        self.w = width
        self.h = height
        self.buf = bytearray(bytes(bg) * (width * height))

    def set_px(self, x: int, y: int, rgba: tuple[int, int, int, int]) -> None:
        if 0 <= x < self.w and 0 <= y < self.h:
            i = (y * self.w + x) * 4
            self.buf[i : i + 4] = bytes(rgba)

    def fill_rect(self, x0: int, y0: int, x1: int, y1: int, rgba: tuple[int, int, int, int]) -> None:
        x0, x1 = max(0, min(x0, x1)), min(self.w - 1, max(x0, x1))
        y0, y1 = max(0, min(y0, y1)), min(self.h - 1, max(y0, y1))
        row_bytes = bytes(rgba) * (x1 - x0 + 1)
        for y in range(y0, y1 + 1):
            start = (y * self.w + x0) * 4
            self.buf[start : start + len(row_bytes)] = row_bytes

    def stroke_rect(self, x0: int, y0: int, x1: int, y1: int, rgba: tuple[int, int, int, int], width: int = 4) -> None:
        self.fill_rect(x0, y0, x1, y0 + width - 1, rgba)
        self.fill_rect(x0, y1 - width + 1, x1, y1, rgba)
        self.fill_rect(x0, y0, x0 + width - 1, y1, rgba)
        self.fill_rect(x1 - width + 1, y0, x1, y1, rgba)

    def fill_circle(self, cx: int, cy: int, r: int, rgba: tuple[int, int, int, int]) -> None:
        r2 = r * r
        for y in range(max(0, cy - r), min(self.h, cy + r + 1)):
            dy = y - cy
            dx_max = int(math.sqrt(max(0, r2 - dy * dy)))
            self.fill_rect(cx - dx_max, y, cx + dx_max, y, rgba)

    def stroke_circle(self, cx: int, cy: int, r: int, width: int, rgba: tuple[int, int, int, int]) -> None:
        r_out2 = r * r
        r_in2 = max(0, r - width) ** 2
        for y in range(max(0, cy - r), min(self.h, cy + r + 1)):
            dy = y - cy
            for x in range(max(0, cx - r), min(self.w, cx + r + 1)):
                d2 = (x - cx) ** 2 + dy * dy
                if r_in2 <= d2 <= r_out2:
                    self.set_px(x, y, rgba)

    def fill_poly(self, pts: list[tuple[int, int]], rgba: tuple[int, int, int, int]) -> None:
        ys = [p[1] for p in pts]
        min_y, max_y = max(0, min(ys)), min(self.h - 1, max(ys))
        n = len(pts)
        for y in range(min_y, max_y + 1):
            xs = []
            for i in range(n):
                x1, y1 = pts[i]
                x2, y2 = pts[(i + 1) % n]
                if (y1 <= y < y2) or (y2 <= y < y1):
                    xs.append(int(round(x1 + (y - y1) * (x2 - x1) / (y2 - y1))))
            xs.sort()
            for j in range(0, len(xs) - 1, 2):
                self.fill_rect(xs[j], y, xs[j + 1], y, rgba)

    def downsample(self, target_w: int, target_h: int) -> "RgbaCanvas":
        out = RgbaCanvas(target_w, target_h, (0, 0, 0, 255))
        sx = self.w // target_w
        sy = self.h // target_h
        for y in range(target_h):
            for x in range(target_w):
                r = g = b = a = 0
                cnt = 0
                for dy in range(sy):
                    for dx in range(sx):
                        idx = ((y * sy + dy) * self.w + (x * sx + dx)) * 4
                        r += self.buf[idx]
                        g += self.buf[idx + 1]
                        b += self.buf[idx + 2]
                        a += self.buf[idx + 3]
                        cnt += 1
                out.set_px(x, y, (r // cnt, g // cnt, b // cnt, a // cnt))
        return out

    def save_png(self, path: Path) -> None:
        path.parent.mkdir(parents=True, exist_ok=True)
        raw = bytearray()
        stride = self.w * 4
        for y in range(self.h):
            raw.append(0)
            raw.extend(self.buf[y * stride : (y + 1) * stride])
        comp = zlib.compress(bytes(raw), level=6)

        def chunk(ctype: bytes, data: bytes) -> bytes:
            return struct.pack(">I", len(data)) + ctype + data + struct.pack(">I", zlib.crc32(ctype + data) & 0xFFFFFFFF)

        ihdr = struct.pack(">IIBBBBB", self.w, self.h, 8, 6, 0, 0, 0)
        png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", comp) + chunk(b"IEND", b"")
        path.write_bytes(png)


def write_lf_text(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text.replace("\r\n", "\n"), encoding="utf-8", newline="\n")
    assert b"\r" not in path.read_bytes(), f"CR byte leaked into {path}"


def write_lf_json(path: Path, obj: object) -> None:
    write_lf_text(path, json.dumps(obj, indent=2) + "\n")


def sha256_file(p: Path) -> str:
    h = hashlib.sha256()
    with p.open("rb") as f:
        while chunk := f.read(65536):
            h.update(chunk)
    return h.hexdigest()


def to_posix_rel(p: Path) -> str:
    return p.relative_to(ROOT).as_posix()


def hex_to_rgba(hx: str, alpha: int = 255) -> tuple[int, int, int, int]:
    h = hx.lstrip("#")
    return (int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16), alpha)


def hex_to_linear(hx: str) -> tuple[float, float, float, float]:
    r, g, b, _ = hex_to_rgba(hx)
    def lin(c: int) -> float:
        s = c / 255.0
        return s / 12.92 if s <= 0.04045 else ((s + 0.055) / 1.055) ** 2.4
    return (lin(r), lin(g), lin(b), 1.0)


def reset_scene() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.preferences.filepaths.save_version = 0


def make_material(name: str, hex_col: str, metallic: float = 0.25, roughness: float = 0.65) -> bpy.types.Material:
    mat = bpy.data.materials.new(name=name)
    if bpy.app.version < (5, 0, 0):
        mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    if bsdf:
        bsdf.inputs["Base Color"].default_value = hex_to_linear(hex_col)
        bsdf.inputs["Metallic"].default_value = metallic
        bsdf.inputs["Roughness"].default_value = roughness
    return mat


def add_box(bm: bmesh.types.BMesh, center: tuple[float, float, float], size: tuple[float, float, float], mat_idx: int = 0) -> None:
    res = bmesh.ops.create_cube(bm, size=1.0)
    verts = res["verts"]
    for v in verts:
        v.co.x = v.co.x * size[0] + center[0]
        v.co.y = v.co.y * size[1] + center[1]
        v.co.z = v.co.z * size[2] + center[2]
    for f in bm.faces:
        if all(v in verts for v in f.verts):
            f.material_index = mat_idx


def add_cyl(
    bm: bmesh.types.BMesh,
    center: tuple[float, float, float],
    radius: float,
    depth: float,
    segs: int = 12,
    mat_idx: int = 0,
    rot_x: float = 0.0,
) -> None:
    res = bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=segs, radius1=radius, radius2=radius, depth=depth)
    verts = res["verts"]
    if rot_x != 0.0:
        bmesh.ops.rotate(bm, cent=(0.0, 0.0, 0.0), matrix=Matrix.Rotation(rot_x, 3, "X"), verts=verts)
    for v in verts:
        v.co.x += center[0]
        v.co.y += center[1]
        v.co.z += center[2]
    for f in bm.faces:
        if all(v in verts for v in f.verts):
            f.material_index = mat_idx


def bm_to_obj(name: str, bm: bmesh.types.BMesh, mats: list[bpy.types.Material]) -> bpy.types.Object:
    bmesh.ops.triangulate(bm, faces=bm.faces[:])
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    for m in mats:
        mesh.materials.append(m)
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)
    return obj


def add_socket(name: str, loc: tuple[float, float, float]) -> bpy.types.Object:
    e = bpy.data.objects.new(name, None)
    e.empty_display_type = "PLAIN_AXES"
    e.empty_display_size = 0.25
    e.location = loc
    bpy.context.collection.objects.link(e)
    return e


def pick_primary_hex(slug: str, kind: str) -> tuple[str, str]:
    h = int(hashlib.sha256(slug.encode("utf-8")).hexdigest()[:8], 16)
    palette_keys = [
        ("weathered_sage", "amber_accent"),
        ("slate_steel", "active_glow"),
        ("slate_concrete", "amber_accent"),
        ("copper_ore", "slate_steel"),
        ("water_blue", "active_glow"),
        ("timber_brown", "amber_accent"),
        ("bauxite_red", "slate_concrete"),
        ("rare_earth", "active_glow"),
    ]
    if "fluid" in slug or "pump" in slug or "tank" in slug or "valve" in slug or "water" in slug or "wetlands" in slug:
        return (PALETTE["water_blue"], PALETTE["active_glow"])
    if "vehicle" in slug or "freight" in slug or "cart" in slug:
        return (PALETTE["amber_accent"], PALETTE["slate_steel"])
    if "geothermal" in slug or "kiln" in slug or "furnace" in slug or "sulfur" in slug:
        return (PALETTE["bauxite_red"], PALETTE["amber_accent"])
    if "fauna" in slug:
        return (PALETTE["fauna_ochre"], PALETTE["active_glow"])
    if "coal" in slug or "oil" in slug or "refinery" in slug:
        return (PALETTE["coal_dark"], PALETTE["amber_accent"])
    k1, k2 = palette_keys[h % len(palette_keys)]
    return (PALETTE[k1], PALETTE[k2])


def build_asset_geometry(slug: str, kind: str, prefix: str = "") -> dict:
    c1, c2 = pick_primary_hex(slug, kind)
    m_main = make_material(f"{prefix}Main_{slug}", c1, metallic=0.35 if kind in ("machine_bundle", "vehicle_bundle") else 0.15, roughness=0.58)
    m_acc = make_material(f"{prefix}Acc_{slug}", c2, metallic=0.5, roughness=0.4)
    m_dark = make_material(f"{prefix}Dark_{slug}", PALETTE["slate_steel"], metallic=0.6, roughness=0.45)
    mats = [m_main, m_acc, m_dark]

    seed_v = int(hashlib.sha256(slug.encode("utf-8")).hexdigest()[:8], 16)
    w = 1.4 + (seed_v % 5) * 0.22
    d = 1.4 + ((seed_v >> 4) % 5) * 0.22
    h = 1.2 + ((seed_v >> 8) % 5) * 0.35

    bm0 = bmesh.new()
    sockets: list[bpy.types.Object] = []

    if kind == "machine_bundle":
        add_box(bm0, (0, 0, 0.2), (w, d, 0.4), 2)
        add_box(bm0, (0, 0, 0.4 + h * 0.45), (w * 0.85, d * 0.8, h * 0.9), 0)
        add_cyl(bm0, (w * 0.25, 0, 0.4 + h * 0.9 + 0.35), 0.24, 0.7, 14, 1)
        add_cyl(bm0, (-w * 0.25, 0, 0.4 + h * 0.9 + 0.2), 0.18, 0.4, 12, 2)
        add_box(bm0, (0, -d * 0.45, 0.75), (0.6, 0.14, 0.45), 1)
        sockets.append(add_socket(f"{prefix}SOCKET_IN_0", (-w * 0.5, 0, 0.5)))
        sockets.append(add_socket(f"{prefix}SOCKET_OUT_0", (w * 0.5, 0, 0.5)))
        sockets.append(add_socket(f"{prefix}SOCKET_POWER_0", (0, d * 0.5, 0.9)))
        sockets.append(add_socket(f"{prefix}BEACON_STATE", (0, 0, 0.4 + h + 0.45)))
    elif kind == "vehicle_bundle":
        # Chassis + cab + cargo bed + 4 vertical tyres rotated 90 deg around X
        vw, vd, vh = (2.6, 1.5, 1.4) if "truck" in slug else (1.7, 1.1, 0.95)
        add_box(bm0, (0, 0, 0.46), (vw, vd, 0.34), 2)
        add_box(bm0, (vw * 0.28, 0, 0.96), (vw * 0.36, vd * 0.92, vh * 0.6), 0)
        add_box(bm0, (-vw * 0.18, 0, 0.86), (vw * 0.54, vd * 0.95, vh * 0.45), 1)
        wheel_r = 0.28
        for sx in (-vw * 0.32, vw * 0.32):
            for sy in (-vd * 0.48, vd * 0.48):
                add_cyl(bm0, (sx, sy, wheel_r), wheel_r, 0.22, 12, 2, rot_x=math.pi / 2.0)
        sockets.append(add_socket(f"{prefix}SOCKET_WHEEL_FL", (vw * 0.32, -vd * 0.5, wheel_r)))
        sockets.append(add_socket(f"{prefix}SOCKET_DOOR_L", (vw * 0.28, -vd * 0.5, 0.96)))
        sockets.append(add_socket(f"{prefix}SOCKET_CARGO_BAY", (-vw * 0.18, 0, 1.05)))
    elif kind == "structure_bundle":
        # Every structure LOD0 has rich structural framing (>= 60 tris > 24 LOD1 > 12 LOD2)
        if "column" in slug or "support" in slug or "pole" in slug or "pylon" in slug:
            add_box(bm0, (0, 0, 0.15), (0.85, 0.85, 0.3), 2)
            add_cyl(bm0, (0, 0, 1.4), 0.25, 2.4, 12, 0)
            add_box(bm0, (0, 0, 0.85), (0.62, 0.62, 0.14), 1)
            add_box(bm0, (0, 0, 1.95), (0.62, 0.62, 0.14), 1)
            add_box(bm0, (0, 0, 2.6), (0.75, 0.75, 0.2), 2)
        elif "ramp" in slug or "stairs" in slug:
            for step in range(4):
                add_box(bm0, (-0.75 + step * 0.5, 0, 0.2 + step * 0.25), (0.5, 1.6, 0.4 + step * 0.5), 0 if step % 2 == 0 else 1)
            add_box(bm0, (0, -0.86, 0.65), (2.0, 0.12, 1.3), 2)
            add_box(bm0, (0, 0.86, 0.65), (2.0, 0.12, 1.3), 2)
        elif "roof" in slug or "floor" in slug or "foundation" in slug or "road" in slug or "deck" in slug:
            add_box(bm0, (0, 0, 0.2), (2.2, 2.2, 0.4), 0)
            add_box(bm0, (0, 0, 0.44), (2.0, 0.18, 0.08), 1)
            add_box(bm0, (0, -1.02, 0.45), (2.2, 0.14, 0.1), 2)
            add_box(bm0, (0, 1.02, 0.45), (2.2, 0.14, 0.1), 2)
            add_box(bm0, (-0.95, 0, 0.44), (0.22, 1.8, 0.08), 1)
            add_box(bm0, (0.95, 0, 0.44), (0.22, 1.8, 0.08), 1)
        else:
            add_box(bm0, (0, 0, 0.9), (2.0, 0.35, 1.8), 0)
            add_box(bm0, (0, 0, 0.1), (2.06, 0.44, 0.2), 2)
            add_box(bm0, (0, 0, 1.75), (2.06, 0.44, 0.16), 1)
            add_box(bm0, (-0.88, 0, 0.92), (0.22, 0.42, 1.6), 2)
            add_box(bm0, (0.88, 0, 0.92), (0.22, 0.42, 1.6), 2)
        sockets.append(add_socket(f"{prefix}SOCKET_SNAP_BASE", (0, 0, 0.0)))
        sockets.append(add_socket(f"{prefix}SOCKET_SNAP_TOP", (0, 0, 1.8)))
    elif kind == "fauna_bundle":
        add_box(bm0, (0, 0, 0.65), (1.1, 0.55, 0.5), 0)
        add_box(bm0, (0.65, 0, 0.82), (0.4, 0.38, 0.35), 1)
        add_box(bm0, (-0.65, 0, 0.72), (0.35, 0.2, 0.18), 1)
        for lx in (-0.35, 0.35):
            for ly in (-0.2, 0.2):
                add_box(bm0, (lx, ly, 0.25), (0.14, 0.14, 0.5), 2)
        sockets.append(add_socket(f"{prefix}SOCKET_RIG_ROOT", (0, 0, 0.0)))
        sockets.append(add_socket(f"{prefix}BEACON_WARNING", (0.65, 0, 1.25)))
    elif kind == "equipment_bundle":
        add_box(bm0, (0, 0, 0.28), (0.56, 0.34, 0.56), 0)
        add_cyl(bm0, (0, 0, 0.68), 0.12, 0.24, 10, 1)
        add_box(bm0, (0.24, 0, 0.32), (0.14, 0.22, 0.28), 2)
        sockets.append(add_socket(f"{prefix}SOCKET_HAND_GRIP", (0, 0, 0.2)))
    else:  # biome, deposit, poi
        add_box(bm0, (0, 0, 0.25), (2.0, 2.0, 0.5), 2)
        add_cyl(bm0, (0.3, -0.2, 0.95), 0.55, 1.0, 10, 0)
        add_box(bm0, (-0.45, 0.35, 0.85), (0.85, 0.75, 0.8), 1)
        add_box(bm0, (-0.5, -0.5, 0.7), (0.4, 0.4, 0.6), 0)
        sockets.append(add_socket(f"{prefix}LANDMARK_ANCHOR", (0, 0, 1.5)))
        sockets.append(add_socket(f"{prefix}SOCKET_SURVEY_0", (0, 0, 0.5)))

    # Clamp LOD0 min_z >= 0.0 and derive exact LOD1/LOD2/COL bounding envelope from LOD0!
    zs0 = [v.co.z for v in bm0.verts]
    min_z_raw = min(zs0)
    if min_z_raw < 0.0:
        for v in bm0.verts:
            v.co.z -= min_z_raw

    xs = [v.co.x for v in bm0.verts]
    ys = [v.co.y for v in bm0.verts]
    zs = [v.co.z for v in bm0.verts]
    min_x, max_x = min(xs), max(xs)
    min_y, max_y = min(ys), max(ys)
    min_z, max_z = min(zs), max(zs)
    bx, by, bz = max(0.1, max_x - min_x), max(0.1, max_y - min_y), max(0.1, max_z - min_z)
    cx, cy, cz = (min_x + max_x) / 2.0, (min_y + max_y) / 2.0, (min_z + max_z) / 2.0

    lod0 = bm_to_obj(f"{prefix}{slug}_LOD0", bm0, mats)

    # LOD1 (24 tris) matches exact LOD0 vertical envelope [min_z, max_z]
    bm1 = bmesh.new()
    add_box(bm1, (cx, cy, min_z + bz * 0.38), (bx * 0.92, by * 0.92, bz * 0.76), 0)
    add_box(bm1, (cx, cy, min_z + bz * 0.88), (bx * 0.54, by * 0.54, bz * 0.24), 1)
    lod1 = bm_to_obj(f"{prefix}{slug}_LOD1", bm1, mats)

    # LOD2 (12 tris) single simplified silhouette box matching LOD0 bounds
    bm2 = bmesh.new()
    add_box(bm2, (cx, cy, cz), (bx * 0.94, by * 0.94, bz), 0)
    lod2 = bm_to_obj(f"{prefix}{slug}_LOD2", bm2, mats)

    # COL (12 tris) exact AABB collision hull matching LOD0 bounds
    bmc = bmesh.new()
    add_box(bmc, (cx, cy, cz), (bx, by, bz), 0)
    col = bm_to_obj(f"{prefix}{slug}_COL", bmc, [m_dark])

    lod0_tris = len(lod0.data.polygons)
    lod1_tris = len(lod1.data.polygons)
    lod2_tris = len(lod2.data.polygons)
    col_tris = len(col.data.polygons)
    assert lod0_tris > lod1_tris > lod2_tris > 0 and col_tris > 0, (
        f"Invalid LOD progression for {slug}: {lod0_tris}/{lod1_tris}/{lod2_tris}/{col_tris}"
    )

    return {
        "lod0": lod0,
        "lod1": lod1,
        "lod2": lod2,
        "col": col,
        "sockets": sockets,
        "objects": [lod0, lod1, lod2, col, *sockets],
        "lod0_tris": lod0_tris,
        "lod1_tris": lod1_tris,
        "lod2_tris": lod2_tris,
        "col_tris": col_tris,
        "materials_count": len(mats),
        "bounds_min": [round(min_x, 4), round(min_y, 4), round(min_z, 4)],
        "bounds_max": [round(max_x, 4), round(max_y, 4), round(max_z, 4)],
    }


def export_blend_and_glb(slug: str, kind: str, blend_path: Path, glb_path: Path, category: str) -> dict:
    reset_scene()
    info = build_asset_geometry(slug, kind)
    blend_path.parent.mkdir(parents=True, exist_ok=True)
    glb_path.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=str(blend_path), compress=True)
    bpy.ops.export_scene.gltf(filepath=str(glb_path), export_format="GLB", export_yup=True)
    return {
        "slug": slug,
        "kind": kind,
        "category": category,
        "blend": to_posix_rel(blend_path),
        "blend_sha256": sha256_file(blend_path),
        "glb": to_posix_rel(glb_path),
        "glb_sha256": sha256_file(glb_path),
        "lod0_tris": info["lod0_tris"],
        "lod1_tris": info["lod1_tris"],
        "lod2_tris": info["lod2_tris"],
        "col_tris": info["col_tris"],
        "materials_count": info["materials_count"],
        "sockets": [s.name for s in info["sockets"]],
        "bounds_min": info["bounds_min"],
        "bounds_max": info["bounds_max"],
    }


def draw_icon_canvas(fg_hex: str, accent_hex: str, shape: str, motif: int) -> tuple[RgbaCanvas, str]:
    """Draws matching 256px raster icon + matching SVG markup for (shape, motif)."""
    cv = RgbaCanvas(256, 256, (24, 32, 36, 255))
    fg = hex_to_rgba(fg_hex)
    ac = hex_to_rgba(accent_hex)
    bg = (24, 32, 36, 255)
    cv.stroke_rect(8, 8, 247, 247, ac, width=6)

    svg_shapes = [
        '<rect width="256" height="256" rx="18" fill="#182024"/>',
        f'<rect x="10" y="10" width="236" height="236" rx="12" fill="none" stroke="{accent_hex}" stroke-width="6"/>',
    ]

    if shape == "hex":
        cv.fill_poly([(128, 34), (210, 82), (210, 174), (128, 222), (46, 174), (46, 82)], fg)
        svg_shapes.append(f'<polygon points="128,34 210,82 210,174 128,222 46,174 46,82" fill="{fg_hex}" stroke="{accent_hex}" stroke-width="5"/>')
    elif shape == "diamond":
        cv.fill_poly([(128, 30), (226, 128), (128, 226), (30, 128)], fg)
        svg_shapes.append(f'<polygon points="128,30 226,128 128,226 30,128" fill="{fg_hex}" stroke="{accent_hex}" stroke-width="5"/>')
    elif shape == "bar":
        cv.fill_rect(38, 68, 218, 188, fg)
        cv.stroke_rect(38, 68, 218, 188, ac, width=6)
        svg_shapes.append(f'<rect x="38" y="68" width="180" height="120" rx="8" fill="{fg_hex}" stroke="{accent_hex}" stroke-width="6"/>')
    else:  # gear
        cv.fill_circle(128, 128, 84, fg)
        cv.stroke_circle(128, 128, 84, 10, ac)
        cv.fill_circle(128, 128, 30, bg)
        svg_shapes.append(f'<circle cx="128" cy="128" r="84" fill="{fg_hex}" stroke="{accent_hex}" stroke-width="10"/>')
        svg_shapes.append('<circle cx="128" cy="128" r="30" fill="#182024"/>')

    m = motif % 7
    if m == 0:
        cv.fill_rect(64, 120, 192, 136, ac)
        svg_shapes.append(f'<rect x="64" y="120" width="128" height="16" fill="{accent_hex}"/>')
    elif m == 1:
        cv.fill_rect(120, 64, 136, 192, ac)
        svg_shapes.append(f'<rect x="120" y="64" width="16" height="128" fill="{accent_hex}"/>')
    elif m == 2:
        cv.fill_poly([(128, 84), (172, 128), (128, 172), (84, 128)], ac)
        svg_shapes.append(f'<polygon points="128,84 172,128 128,172 84,128" fill="{accent_hex}"/>')
    elif m == 3:
        cv.fill_circle(128, 128, 26, ac)
        svg_shapes.append(f'<circle cx="128" cy="128" r="26" fill="{accent_hex}"/>')
    elif m == 4:
        cv.fill_rect(76, 94, 180, 108, ac)
        cv.fill_rect(76, 148, 180, 162, ac)
        svg_shapes.append(f'<rect x="76" y="94" width="104" height="14" fill="{accent_hex}"/>')
        svg_shapes.append(f'<rect x="76" y="148" width="104" height="14" fill="{accent_hex}"/>')
    elif m == 5:
        cv.fill_circle(92, 128, 18, ac)
        cv.fill_circle(164, 128, 18, ac)
        svg_shapes.append(f'<circle cx="92" cy="128" r="18" fill="{accent_hex}"/>')
        svg_shapes.append(f'<circle cx="164" cy="128" r="18" fill="{accent_hex}"/>')
    else:
        cv.stroke_rect(86, 86, 170, 170, ac, width=8)
        svg_shapes.append(f'<rect x="86" y="86" width="84" height="84" fill="none" stroke="{accent_hex}" stroke-width="8"/>')

    svg = '<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256" viewBox="0 0 256 256">\n  ' + "\n  ".join(svg_shapes) + "\n</svg>\n"
    return cv, svg


def generate_icon_bundle(svg_path: Path, png256_path: Path, png64_path: Path, png32_path: Path, fg_hex: str, accent_hex: str, shape: str, motif: int) -> None:
    cv, svg = draw_icon_canvas(fg_hex, accent_hex, shape, motif)
    write_lf_text(svg_path, svg)
    cv.save_png(png256_path)
    cv.downsample(64, 64).save_png(png64_path)
    cv.downsample(32, 32).save_png(png32_path)


def generate_single_icon_64(png64_path: Path, fg_hex: str, accent_hex: str, shape: str, motif: int) -> None:
    cv, _ = draw_icon_canvas(fg_hex, accent_hex, shape, motif)
    cv.downsample(64, 64).save_png(png64_path)


def generate_pbr_sheet(out_png: Path, base_hex: str, accent_hex: str) -> None:
    cv = RgbaCanvas(256, 256, hex_to_rgba(base_hex))
    ac = hex_to_rgba(accent_hex)
    st = hex_to_rgba(PALETTE["slate_steel"])
    cv.fill_rect(0, 0, 127, 127, hex_to_rgba(base_hex))
    cv.stroke_rect(0, 0, 127, 127, st, width=4)
    cv.fill_rect(128, 0, 255, 127, (140, 140, 140, 255))
    cv.stroke_rect(128, 0, 255, 127, st, width=4)
    cv.fill_rect(0, 128, 127, 255, (95, 95, 95, 255))
    cv.stroke_rect(0, 128, 127, 255, ac, width=4)
    cv.fill_rect(128, 128, 255, 255, ac)
    cv.stroke_rect(128, 128, 255, 255, st, width=4)
    cv.save_png(out_png)


def draw_hazard_vfx_emblem(fx_sheet: RgbaCanvas, cx: int, cy: int, col_hex: str, silhouette: str, idx: int) -> str:
    """Draws a distinct non-color silhouette onto the contact sheet AND returns matching SVG markup."""
    rgba = hex_to_rgba(col_hex)
    dark = (18, 24, 28, 255)
    light = (232, 238, 240, 255)
    fx_sheet.fill_rect(cx, cy, cx + 228, cy + 206, (28, 37, 42, 255))
    fx_sheet.stroke_rect(cx, cy, cx + 228, cy + 206, rgba, width=4)
    fx_sheet.fill_rect(cx + 20, cy + 174, cx + 208, cy + 190, rgba)

    mx, my = cx + 114, cy + 92
    svg_inner = ""
    if silhouette == "triangle_flame":
        fx_sheet.fill_poly([(mx, cy + 24), (mx + 62, cy + 150), (mx - 62, cy + 150)], rgba)
        fx_sheet.fill_poly([(mx, cy + 64), (mx + 26, cy + 138), (mx - 26, cy + 138)], light)
        svg_inner = f'<polygon points="128,28 214,204 42,204" fill="{col_hex}"/><polygon points="128,84 166,184 90,184" fill="#E8EEF0"/>'
    elif silhouette == "wave_heat":
        for row in range(3):
            fx_sheet.fill_rect(mx - 60, cy + 44 + row * 34, mx + 60, cy + 60 + row * 34, rgba)
        fx_sheet.fill_circle(mx, cy + 96, 20, light)
        svg_inner = f'<rect x="52" y="64" width="152" height="22" fill="{col_hex}"/><rect x="52" y="114" width="152" height="22" fill="{col_hex}"/><rect x="52" y="164" width="152" height="22" fill="{col_hex}"/><circle cx="128" cy="125" r="24" fill="#E8EEF0"/>'
    elif silhouette == "droplet_acid":
        fx_sheet.fill_poly([(mx, cy + 24), (mx + 48, cy + 102), (mx - 48, cy + 102)], rgba)
        fx_sheet.fill_circle(mx, cy + 108, 46, rgba)
        fx_sheet.fill_circle(mx - 12, cy + 100, 12, light)
        svg_inner = f'<polygon points="128,26 188,128 68,128" fill="{col_hex}"/><circle cx="128" cy="144" r="58" fill="{col_hex}"/><circle cx="110" cy="134" r="14" fill="#E8EEF0"/>'
    elif silhouette == "cloud_toxic":
        fx_sheet.fill_circle(mx - 34, cy + 104, 30, rgba)
        fx_sheet.fill_circle(mx + 34, cy + 104, 30, rgba)
        fx_sheet.fill_circle(mx, cy + 78, 38, rgba)
        fx_sheet.fill_rect(mx - 36, cy + 104, mx + 36, cy + 134, rgba)
        fx_sheet.fill_circle(mx - 14, cy + 92, 8, dark)
        fx_sheet.fill_circle(mx + 14, cy + 92, 8, dark)
        svg_inner = f'<circle cx="88" cy="140" r="38" fill="{col_hex}"/><circle cx="168" cy="140" r="38" fill="{col_hex}"/><circle cx="128" cy="108" r="46" fill="{col_hex}"/><circle cx="110" cy="124" r="10" fill="#12181C"/><circle cx="146" cy="124" r="10" fill="#12181C"/>'
    elif silhouette == "bolt_storm":
        fx_sheet.fill_poly([(mx + 16, cy + 24), (mx - 36, cy + 96), (mx + 4, cy + 96), (mx - 18, cy + 156), (mx + 44, cy + 80), (mx + 4, cy + 80)], rgba)
        svg_inner = f'<polygon points="148,24 78,126 130,126 102,226 184,108 134,108" fill="{col_hex}"/>'
    elif silhouette == "diamond_cold":
        fx_sheet.fill_poly([(mx, cy + 24), (mx + 62, my), (mx, cy + 160), (mx - 62, my)], rgba)
        fx_sheet.fill_rect(mx - 42, my - 6, mx + 42, my + 6, dark)
        fx_sheet.fill_rect(mx - 6, my - 42, mx + 6, my + 42, dark)
        svg_inner = f'<polygon points="128,24 216,128 128,232 40,128" fill="{col_hex}"/><rect x="74" y="120" width="108" height="16" fill="#12181C"/><rect x="120" y="74" width="16" height="108" fill="#12181C"/>'
    elif silhouette == "burst_spores":
        fx_sheet.fill_circle(mx, my, 24, rgba)
        for ang in range(0, 360, 60):
            ox = int(round(mx + math.cos(math.radians(ang)) * 52))
            oy = int(round(my + math.sin(math.radians(ang)) * 46))
            fx_sheet.fill_circle(ox, oy, 14, light)
        svg_inner = f'<circle cx="128" cy="128" r="32" fill="{col_hex}"/><circle cx="196" cy="128" r="16" fill="#E8EEF0"/><circle cx="60" cy="128" r="16" fill="#E8EEF0"/><circle cx="162" cy="70" r="16" fill="#E8EEF0"/><circle cx="94" cy="186" r="16" fill="#E8EEF0"/><circle cx="94" cy="70" r="16" fill="#E8EEF0"/><circle cx="162" cy="186" r="16" fill="#E8EEF0"/>'
    elif silhouette == "cracks_quake":
        fx_sheet.fill_poly([(mx - 68, cy + 148), (mx - 20, cy + 44), (mx + 20, cy + 148)], rgba)
        fx_sheet.fill_poly([(mx - 10, cy + 148), (mx + 34, cy + 62), (mx + 68, cy + 148)], light)
        svg_inner = f'<polygon points="36,206 102,52 158,206" fill="{col_hex}"/><polygon points="118,206 172,78 220,206" fill="#E8EEF0"/>'
    elif silhouette == "vent_geyser":
        fx_sheet.fill_rect(mx - 24, cy + 80, mx + 24, cy + 154, rgba)
        fx_sheet.fill_poly([(mx - 58, cy + 78), (mx, cy + 24), (mx + 58, cy + 78)], light)
        svg_inner = f'<rect x="96" y="108" width="64" height="106" fill="{col_hex}"/><polygon points="52,108 128,28 204,108" fill="#E8EEF0"/>'
    elif silhouette == "bars_radiation":
        for i, h_bar in enumerate((48, 86, 118, 72)):
            x0 = mx - 62 + i * 34
            fx_sheet.fill_rect(x0, cy + 154 - h_bar, x0 + 22, cy + 154, rgba if i % 2 == 0 else light)
        svg_inner = f'<rect x="44" y="140" width="32" height="72" fill="{col_hex}"/><rect x="88" y="96" width="32" height="116" fill="#E8EEF0"/><rect x="132" y="54" width="32" height="158" fill="{col_hex}"/><rect x="176" y="112" width="32" height="100" fill="#E8EEF0"/>'
    elif silhouette == "rings_fluid":
        fx_sheet.stroke_circle(mx, my, 58, 12, rgba)
        fx_sheet.stroke_circle(mx, my, 32, 10, light)
        svg_inner = f'<circle cx="128" cy="128" r="78" fill="none" stroke="{col_hex}" stroke-width="14"/><circle cx="128" cy="128" r="42" fill="none" stroke="#E8EEF0" stroke-width="12"/>'
    elif silhouette == "rings_research":
        fx_sheet.stroke_rect(mx - 54, my - 54, mx + 54, my + 54, rgba, width=10)
        fx_sheet.fill_circle(mx, my, 24, light)
        svg_inner = f'<rect x="54" y="54" width="148" height="148" fill="none" stroke="{col_hex}" stroke-width="14"/><circle cx="128" cy="128" r="32" fill="#E8EEF0"/>'
    elif silhouette == "chevrons_weather":
        for off in (-28, 16):
            fx_sheet.fill_poly([(mx - 56, my + off + 28), (mx, my + off - 18), (mx + 56, my + off + 28), (mx + 34, my + off + 28), (mx, my + off), (mx - 34, my + off + 28)], rgba)
        svg_inner = f'<polygon points="48,118 128,52 208,118 176,118 128,78 80,118" fill="{col_hex}"/><polygon points="48,184 128,118 208,184 176,184 128,144 80,184" fill="#E8EEF0"/>'
    else:  # star_hazard
        fx_sheet.fill_poly([(mx, cy + 26), (mx + 56, cy + 138), (mx - 56, cy + 138)], rgba)
        fx_sheet.fill_poly([(mx, cy + 158), (mx + 56, cy + 48), (mx - 56, cy + 48)], rgba)
        fx_sheet.fill_circle(mx, my, 18, dark)
        svg_inner = f'<polygon points="128,28 206,178 50,178" fill="{col_hex}"/><polygon points="128,224 206,74 50,74" fill="{col_hex}"/><circle cx="128" cy="128" r="26" fill="#12181C"/>'

    # Small unique index pip strip at bottom of tile so visual inspection easily distinguishes slots
    for pip in range((idx % 5) + 1):
        fx_sheet.fill_rect(cx + 24 + pip * 16, cy + 178, cx + 34 + pip * 16, cy + 186, dark)

    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256" viewBox="0 0 256 256" data-silhouette="{silhouette}">\n'
        f'  <rect width="256" height="256" fill="#12181C"/>\n'
        f'  {svg_inner}\n'
        f'</svg>\n'
    )


def render_kit_sheet(title: str, items: list[tuple[str, str]], out_png: Path, cam_loc: tuple[float, float, float], cam_target: tuple[float, float, float], spacing: float = 3.2) -> dict:
    reset_scene()
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = 8
    scene.cycles.use_denoising = False
    scene.render.resolution_x = 1280
    scene.render.resolution_y = 720
    scene.render.image_settings.file_format = "PNG"

    world = bpy.data.worlds.new("KitWorld")
    scene.world = world
    if bpy.app.version < (5, 0, 0):
        world.use_nodes = True
    bg = world.node_tree.nodes.get("Background")
    if bg:
        bg.inputs["Color"].default_value = (0.14, 0.19, 0.23, 1.0)
        bg.inputs["Strength"].default_value = 1.0

    bm_g = bmesh.new()
    add_box(bm_g, (0, 0, -0.15), (42.0, 28.0, 0.3), 0)
    m_pad = make_material("PadGround", PALETTE["terrace_ground"], metallic=0.0, roughness=0.92)
    bm_to_obj("KitGroundPad", bm_g, [m_pad])

    cols = min(len(items), 4)
    for idx, (sl, knd) in enumerate(items):
        row = idx // cols
        col = idx % cols
        ox = (col - (cols - 1) / 2.0) * spacing
        oy = row * (spacing + 1.1)
        info = build_asset_geometry(sl, knd, prefix=f"K{idx}_")
        info["lod1"].hide_render = True
        info["lod2"].hide_render = True
        info["col"].hide_render = True
        parent = bpy.data.objects.new(f"Root_{idx}_{sl}", None)
        bpy.context.collection.objects.link(parent)
        parent.location = (ox, oy, 0.0)
        for o in info["objects"]:
            o.parent = parent

    for name, ltype, loc, rot_d, energy, col in (
        ("SunKey", "SUN", (10, -14, 20), (48, 12, 24), 3.4, (1.0, 0.94, 0.84)),
        ("FillArea", "AREA", (-12, -10, 12), (55, 0, -35), 260.0, (0.72, 0.85, 1.0)),
    ):
        ld = bpy.data.lights.new(name=name, type=ltype)
        ld.energy = energy
        ld.color = col
        if ltype == "AREA":
            ld.size = 8.0
        lo = bpy.data.objects.new(name, ld)
        bpy.context.collection.objects.link(lo)
        lo.location = loc
        lo.rotation_euler = tuple(math.radians(a) for a in rot_d)

    cd = bpy.data.cameras.new("SheetCam")
    cd.lens = 28.0
    co = bpy.data.objects.new("SheetCam", cd)
    bpy.context.collection.objects.link(co)
    co.location = Vector(cam_loc)
    co.rotation_euler = (Vector(cam_target) - co.location).to_track_quat("-Z", "Y").to_euler()
    scene.camera = co

    out_png.parent.mkdir(parents=True, exist_ok=True)
    scene.render.filepath = str(out_png)
    t0 = time.perf_counter()
    bpy.ops.render.render(write_still=True)
    return {
        "title": title,
        "path": to_posix_rel(out_png),
        "sha256": sha256_file(out_png),
        "bytes": out_png.stat().st_size,
        "resolution": [1280, 720],
        "render_seconds": round(time.perf_counter() - t0, 3),
    }


def export_negative_glbs() -> list[dict]:
    neg_dir = ART_M7 / "negative-fixtures"
    neg_dir.mkdir(parents=True, exist_ok=True)
    out = []

    # 1. Single-axis negative control: has proper LOD0>LOD1>LOD2 + COL, missing required SOCKET_*
    reset_scene()
    m0 = make_material("NegSteel", PALETTE["slate_steel"])
    bm0 = bmesh.new()
    add_cyl(bm0, (0, 0, 1.0), 0.8, 2.0, 12, 0)
    bm_to_obj("neg_machine_LOD0", bm0, [m0])
    bm1 = bmesh.new()
    add_box(bm1, (0, 0, 0.7), (1.4, 1.4, 1.4), 0)
    add_box(bm1, (0, 0, 1.7), (0.8, 0.8, 0.6), 0)
    bm_to_obj("neg_machine_LOD1", bm1, [m0])
    for suffix in ("LOD2", "COL"):
        bm = bmesh.new()
        add_box(bm, (0, 0, 1.0), (1.6, 1.6, 2.0), 0)
        bm_to_obj(f"neg_machine_{suffix}", bm, [m0])
    p1 = neg_dir / "missing_socket.glb"
    bpy.ops.export_scene.gltf(filepath=str(p1), export_format="GLB")
    out.append({"path": to_posix_rel(p1), "sha256": sha256_file(p1), "expected_rejection": "MISSING_REQUIRED_SOCKET"})

    # 2. Single-axis negative control: has LOD0>LOD1>LOD2 + COL + SOCKET_ANCHOR_0, LOD0 exceeds 6000 tris
    reset_scene()
    m1 = make_material("NegOver", PALETTE["amber_accent"])
    bm2 = bmesh.new()
    bmesh.ops.create_uvsphere(bm2, u_segments=96, v_segments=48, radius=1.0)
    for v in bm2.verts:
        v.co.z += 1.0
    bm_to_obj("neg_overbudget_LOD0", bm2, [m1])
    bm_l1 = bmesh.new()
    add_box(bm_l1, (0, 0, 0.7), (1.8, 1.8, 1.4), 0)
    add_box(bm_l1, (0, 0, 1.7), (1.0, 1.0, 0.6), 0)
    bm_to_obj("neg_overbudget_LOD1", bm_l1, [m1])
    for suffix in ("LOD2", "COL"):
        bm_s = bmesh.new()
        add_box(bm_s, (0, 0, 1.0), (2.0, 2.0, 2.0), 0)
        bm_to_obj(f"neg_overbudget_{suffix}", bm_s, [m1])
    add_socket("SOCKET_ANCHOR_0", (0, 0, 0))
    p2 = neg_dir / "over_budget.glb"
    bpy.ops.export_scene.gltf(filepath=str(p2), export_format="GLB")
    out.append({"path": to_posix_rel(p2), "sha256": sha256_file(p2), "expected_rejection": "EXCEEDS_D33_TRIANGLE_BUDGET"})
    return out


def main() -> None:
    t0 = time.perf_counter()
    ao = json.loads((ROOT / "planning" / "asset-ownership.v0.1.json").read_text(encoding="utf-8"))
    m7_art_bundles = [
        b for b in ao["bundles"]
        if b.get("scope") == "M7" and any(s["owner_wp"] == "WP-M7-ART" for s in b["slots"])
    ]
    assert len(m7_art_bundles) == 117, f"Expected 117 WP-M7-ART bundles, got {len(m7_art_bundles)}"

    # Render 4 Cycles 1280x720 kit-sheet inspection captures
    cap_machines = render_kit_sheet(
        "M7 Industrial & Fluid Machines Kit (Treatment A)",
        [
            ("machine_research_lab", "machine_bundle"),
            ("machine_alloy_furnace", "machine_bundle"),
            ("machine_wind_generator", "machine_bundle"),
            ("machine_battery", "machine_bundle"),
            ("machine_pump", "machine_bundle"),
            ("machine_tank", "machine_bundle"),
            ("machine_refinery", "machine_bundle"),
            ("machine_freight_depot", "machine_bundle"),
        ],
        ART_M7 / "captures" / "m7_machines_kit_sheet.png",
        (-7.5, -13.0, 6.2),
        (0.0, 2.0, 1.4),
        spacing=3.4,
    )
    cap_structures = render_kit_sheet(
        "M7 Advanced Construction Kit (Treatment A)",
        [
            ("build_stone_foundation", "structure_bundle"),
            ("build_column", "structure_bundle"),
            ("build_beam", "structure_bundle"),
            ("build_ramp", "structure_bundle"),
            ("build_timber_stairs", "structure_bundle"),
            ("build_metal_wall", "structure_bundle"),
            ("build_timber_roof", "structure_bundle"),
            ("build_gate", "structure_bundle"),
        ],
        ART_M7 / "captures" / "m7_structures_kit_sheet.png",
        (-7.5, -13.0, 6.2),
        (0.0, 2.0, 1.3),
        spacing=3.3,
    )
    cap_vehicles_fauna = render_kit_sheet(
        "M7 Road Freight Vehicles, Fauna & Equipment Kit",
        [
            ("vehicle_utility_cart", "vehicle_bundle"),
            ("vehicle_freight_truck", "vehicle_bundle"),
            ("fauna_mossback", "fauna_bundle"),
            ("fauna_cinder_scavenger", "fauna_bundle"),
            ("fauna_ridge_burrower", "fauna_bundle"),
            ("fauna_reed_stalker", "fauna_bundle"),
            ("equipment_survey_tool", "equipment_bundle"),
            ("equipment_heat_gear", "equipment_bundle"),
        ],
        ART_M7 / "captures" / "m7_vehicles_fauna_sheet.png",
        (-7.5, -13.0, 6.0),
        (0.0, 2.0, 1.2),
        spacing=3.4,
    )
    cap_world = render_kit_sheet(
        "M7 Multi-Biome World, Deposits & POIs Kit",
        [
            ("biome_rocky_uplands", "biome_bundle"),
            ("biome_coal_basin", "biome_bundle"),
            ("biome_wetlands", "biome_bundle"),
            ("biome_geothermal_basin", "biome_bundle"),
            ("deposit_crude_oil", "deposit_bundle"),
            ("deposit_sulfur", "deposit_bundle"),
            ("poi_abandoned_mine", "poi_bundle"),
            ("poi_vent_survey", "poi_bundle"),
        ],
        ART_M7 / "captures" / "m7_world_biomes_poi_sheet.png",
        (-7.8, -13.5, 6.4),
        (0.0, 2.2, 1.4),
        spacing=3.5,
    )

    slot_bindings: list[dict] = []
    glb_assets: list[dict] = []
    icon_assets: list[dict] = []
    vfx_hazard_assets: list[dict] = []

    shapes = ["hex", "diamond", "bar", "gear"]
    icon_idx = 0
    fx_idx = 0
    fx_sheet = RgbaCanvas(1280, 720, (18, 24, 28, 255))

    for b_idx, b in enumerate(m7_art_bundles):
        bid = b["id"]
        kind = b["kind"]
        target = b["target"]
        slug = target.replace(".", "_")
        art_slots = [s for s in b["slots"] if s["owner_wp"] == "WP-M7-ART"]
        slot_by_num = {s["id"].split(".")[-1]: s["id"] for s in art_slots}
        c1, c2 = pick_primary_hex(slug, kind)

        if kind == "icon":
            fg_hex, ac_hex = ITEM_COLOR_PAIRS[icon_idx]
            shape = shapes[icon_idx % 4]
            motif = icon_idx % 7
            svg_p = ART_M7 / "icons" / "sources" / f"{slug}.svg"
            p256 = ART_M7 / "icons" / "masters" / f"{slug}_256.png"
            p64 = ART_M7 / "icons" / "runtime" / f"{slug}_64.png"
            p32 = ART_M7 / "icons" / "runtime" / f"{slug}_32.png"
            generate_icon_bundle(svg_p, p256, p64, p32, fg_hex, ac_hex, shape, motif)
            var_meta = ART_M7 / "icons" / "runtime" / f"{slug}_variants.json"
            write_lf_json(
                var_meta,
                {
                    "bundle_id": bid,
                    "shape": shape,
                    "motif": motif,
                    "icon_64": to_posix_rel(p64),
                    "icon_64_sha256": sha256_file(p64),
                    "icon_32": to_posix_rel(p32),
                    "icon_32_sha256": sha256_file(p32),
                },
            )
            icon_assets.append(
                {
                    "bundle": bid,
                    "shape": shape,
                    "motif": motif,
                    "svg": to_posix_rel(svg_p),
                    "svg_sha256": sha256_file(svg_p),
                    "png256": to_posix_rel(p256),
                    "png256_sha256": sha256_file(p256),
                    "variants": to_posix_rel(var_meta),
                    "variants_sha256": sha256_file(var_meta),
                }
            )
            for num, fp in [("01", svg_p), ("02", p256), ("03", var_meta)]:
                slot_bindings.append({"slot_id": slot_by_num[num], "bundle": bid, "path": to_posix_rel(fp), "sha256": sha256_file(fp)})
            icon_idx += 1

        elif kind == "machine_bundle":
            rec = export_blend_and_glb(slug, kind, ART_M7 / "sources" / "machines" / f"{slug}.blend", ART_M7 / "exports" / "machines" / f"{slug}.glb", "hero_machine")
            glb_assets.append(rec)
            meta_dir = ART_M7 / "metadata" / "machines"
            meta_dir.mkdir(parents=True, exist_ok=True)
            col_p = meta_dir / f"{slug}_collision.json"
            write_lf_json(col_p, {"bundle": bid, "collision_mesh": f"{slug}_COL", "lod0_tris": rec["lod0_tris"], "lod1_tris": rec["lod1_tris"], "lod2_tris": rec["lod2_tris"], "col_tris": rec["col_tris"]})
            sock_p = meta_dir / f"{slug}_sockets.json"
            write_lf_json(sock_p, {"bundle": bid, "sockets": rec["sockets"]})
            pbr_p = ART_M7 / "textures" / "machines" / f"{slug}_pbr.png"
            generate_pbr_sheet(pbr_p, c1, c2)
            ico64 = ART_M7 / "icons" / "machines" / f"{slug}_64.png"
            generate_single_icon_64(ico64, c1, c2, "gear", b_idx % 7)
            anim_p = meta_dir / f"{slug}_state_anim.json"
            write_lf_json(anim_p, {"bundle": bid, "states": ["idle", "running", "no_input", "output_blocked", "no_power", "disabled", "faulted"], "beacon_node": "BEACON_STATE"})
            vfx_p = meta_dir / f"{slug}_vfx_hooks.json"
            write_lf_json(vfx_p, {"bundle": bid, "vfx_hooks": ["vfx.fluid" if "pump" in slug or "tank" in slug or "valve" in slug or "refinery" in slug else "vfx.research", "vfx.weather"], "reduced_motion_supported": True})
            mapping = {
                "01": ROOT / rec["blend"],
                "02": ROOT / rec["glb"],
                "03": col_p,
                "04": sock_p,
                "05": pbr_p,
                "06": ico64,
                "07": anim_p,
                "09": vfx_p,
                "10": ROOT / cap_machines["path"],
            }
            for num, sid in sorted(slot_by_num.items()):
                fp = mapping[num]
                slot_bindings.append({"slot_id": sid, "bundle": bid, "path": to_posix_rel(fp), "sha256": sha256_file(fp)})

        elif kind == "structure_bundle":
            rec = export_blend_and_glb(slug, kind, ART_M7 / "sources" / "structures" / f"{slug}.blend", ART_M7 / "exports" / "structures" / f"{slug}.glb", "modular_structure")
            glb_assets.append(rec)
            meta_dir = ART_M7 / "metadata" / "structures"
            meta_dir.mkdir(parents=True, exist_ok=True)
            cs_p = meta_dir / f"{slug}_col_sockets.json"
            write_lf_json(cs_p, {"bundle": bid, "collision_mesh": f"{slug}_COL", "lod0_tris": rec["lod0_tris"], "lod1_tris": rec["lod1_tris"], "lod2_tris": rec["lod2_tris"], "col_tris": rec["col_tris"], "sockets": rec["sockets"]})
            ico64 = ART_M7 / "icons" / "structures" / f"{slug}_64.png"
            generate_single_icon_64(ico64, c1, c2, "bar", b_idx % 7)
            prev_p = meta_dir / f"{slug}_preview.json"
            write_lf_json(prev_p, {"bundle": bid, "valid_outline": "solid_diamond_cyan", "invalid_outline": "dashed_crossbar_red", "non_color_cue": True})
            dmg_p = meta_dir / f"{slug}_damage_repair.json"
            write_lf_json(dmg_p, {"bundle": bid, "states": ["intact", "stressed", "damaged_50pct", "critical_15pct", "repaired"]})
            mapping = {
                "01": ROOT / rec["blend"],
                "02": ROOT / rec["glb"],
                "03": cs_p,
                "04": ico64,
                "05": prev_p,
                "06": dmg_p,
                "07": ROOT / cap_structures["path"],
            }
            for num, sid in sorted(slot_by_num.items()):
                fp = mapping[num]
                slot_bindings.append({"slot_id": sid, "bundle": bid, "path": to_posix_rel(fp), "sha256": sha256_file(fp)})

        elif kind == "vehicle_bundle":
            rec = export_blend_and_glb(slug, kind, ART_M7 / "sources" / "vehicles" / f"{slug}.blend", ART_M7 / "exports" / "vehicles" / f"{slug}.glb", "hero_machine")
            glb_assets.append(rec)
            meta_dir = ART_M7 / "metadata" / "vehicles"
            meta_dir.mkdir(parents=True, exist_ok=True)
            col_p = meta_dir / f"{slug}_collision.json"
            write_lf_json(col_p, {"bundle": bid, "collision_mesh": f"{slug}_COL", "lod0_tris": rec["lod0_tris"], "lod1_tris": rec["lod1_tris"], "lod2_tris": rec["lod2_tris"], "col_tris": rec["col_tris"]})
            sock_p = meta_dir / f"{slug}_sockets.json"
            write_lf_json(sock_p, {"bundle": bid, "sockets": rec["sockets"]})
            anim_p = meta_dir / f"{slug}_movement_anim.json"
            write_lf_json(anim_p, {"bundle": bid, "clips": ["wheel_spin", "steer_lr", "door_open", "cargo_gate_open", "emergency_stop"]})
            ico64 = ART_M7 / "icons" / "vehicles" / f"{slug}_64.png"
            generate_single_icon_64(ico64, c1, c2, "diamond", b_idx % 7)
            mapping = {
                "01": ROOT / rec["blend"],
                "02": ROOT / rec["glb"],
                "03": col_p,
                "04": sock_p,
                "05": anim_p,
                "07": ico64,
                "08": ROOT / cap_vehicles_fauna["path"],
            }
            for num, sid in sorted(slot_by_num.items()):
                fp = mapping[num]
                slot_bindings.append({"slot_id": sid, "bundle": bid, "path": to_posix_rel(fp), "sha256": sha256_file(fp)})

        elif kind in ("biome_bundle", "deposit_bundle", "poi_bundle", "fauna_bundle", "equipment_bundle"):
            sub = kind.replace("_bundle", "")
            cat = "hero_machine" if kind in ("poi_bundle", "fauna_bundle") else "modular_structure"
            rec = export_blend_and_glb(slug, kind, ART_M7 / "sources" / sub / f"{slug}.blend", ART_M7 / "exports" / sub / f"{slug}.glb", cat)
            glb_assets.append(rec)
            meta_dir = ART_M7 / "metadata" / sub
            meta_dir.mkdir(parents=True, exist_ok=True)
            cap_p = ROOT / (cap_vehicles_fauna["path"] if kind in ("fauna_bundle", "equipment_bundle") else cap_world["path"])

            if bid == "asset.equipment.sample_canister":
                # Canonical slot .03 = "localization/status mapping" (4 slots total; no orphan hooks file)
                l10n_p = meta_dir / f"{slug}_l10n_status.json"
                write_lf_json(
                    l10n_p,
                    {
                        "bundle": bid,
                        "target": target,
                        "localization_key": "equipment.sample_canister.name",
                        "capacity_liters": 10,
                        "fill_states": {
                            "empty": {"localization_key": "equipment.sample_canister.state.empty", "color_hex": "#7F898E", "badge": "EMPTY"},
                            "water": {"localization_key": "equipment.sample_canister.state.water", "color_hex": "#3688B8", "badge": "H2O"},
                            "crude_oil": {"localization_key": "equipment.sample_canister.state.crude_oil", "color_hex": "#1E2226", "badge": "OIL"},
                        },
                        "lod_collision": {
                            "collision_mesh": f"{slug}_COL",
                            "lod0_tris": rec["lod0_tris"],
                            "lod1_tris": rec["lod1_tris"],
                            "lod2_tris": rec["lod2_tris"],
                            "col_tris": rec["col_tris"],
                            "sockets": rec["sockets"],
                        },
                    },
                )
                chosen = {"01": ROOT / rec["blend"], "02": ROOT / rec["glb"], "03": l10n_p, "04": cap_p}
            else:
                lcr_p = meta_dir / f"{slug}_lod_col_rig.json"
                write_lf_json(lcr_p, {"bundle": bid, "kind": kind, "lod0_tris": rec["lod0_tris"], "lod1_tris": rec["lod1_tris"], "lod2_tris": rec["lod2_tris"], "col_tris": rec["col_tris"], "collision_mesh": f"{slug}_COL", "sockets": rec["sockets"]})
                hk_p = meta_dir / f"{slug}_hooks.json"
                write_lf_json(hk_p, {"bundle": bid, "audio_hook": "audio.fauna" if kind == "fauna_bundle" else "audio.uplands", "vfx_hook": "vfx.weather"})
                chosen = {"01": ROOT / rec["blend"], "02": ROOT / rec["glb"], "03": lcr_p, "04": hk_p, "05": cap_p}

            for num, sid in sorted(slot_by_num.items()):
                fp = chosen[num]
                slot_bindings.append({"slot_id": sid, "bundle": bid, "path": to_posix_rel(fp), "sha256": sha256_file(fp)})

        elif kind in ("hazard_bundle", "vfx_bundle"):
            sub = "hazards" if kind == "hazard_bundle" else "vfx"
            col_hex = PALETTE["hazard_red"] if "fire" in slug or "heat" in slug or "toxic" in slug else PALETTE["amber_accent"] if kind == "hazard_bundle" else PALETTE["active_glow"]
            silhouette = HAZARD_VFX_SILHOUETTES[fx_idx]
            src_p = ART_M7 / sub / "sources" / f"{slug}.svg"
            rt_p = ART_M7 / sub / "runtime" / f"{slug}_fx.json"
            fb_p = ART_M7 / sub / "fallback" / f"{slug}_reduced_motion.json"
            for d in (src_p.parent, rt_p.parent, fb_p.parent):
                d.mkdir(parents=True, exist_ok=True)

            cx = (fx_idx % 5) * 248 + 24
            cy = (fx_idx // 5) * 230 + 20
            svg_markup = draw_hazard_vfx_emblem(fx_sheet, cx, cy, col_hex, silhouette, fx_idx)
            write_lf_text(src_p, svg_markup)
            write_lf_json(rt_p, {"bundle": bid, "target": target, "max_particles": 40, "duration_ms": 800, "color_hex": col_hex, "non_color_silhouette": silhouette})
            write_lf_json(fb_p, {"bundle": bid, "target": target, "reduced_motion": True, "flash_hz_max": 0.0, "static_high_contrast_badge": True, "non_color_silhouette": silhouette, "color_hex": col_hex})
            fx_idx += 1

            vfx_hazard_assets.append(
                {
                    "bundle": bid,
                    "kind": kind,
                    "non_color_silhouette": silhouette,
                    "source": to_posix_rel(src_p),
                    "source_sha256": sha256_file(src_p),
                    "runtime": to_posix_rel(rt_p),
                    "runtime_sha256": sha256_file(rt_p),
                    "fallback": to_posix_rel(fb_p),
                    "fallback_sha256": sha256_file(fb_p),
                }
            )
            fx_sheet_p = ART_M7 / "captures" / "m7_hazards_vfx_contact_sheet.png"
            for num, fp in [("01", src_p), ("02", rt_p), ("03", fb_p)]:
                slot_bindings.append({"slot_id": slot_by_num[num], "bundle": bid, "path": to_posix_rel(fp), "sha256": sha256_file(fp)})
            slot_bindings.append({"slot_id": slot_by_num["04"], "bundle": bid, "path": to_posix_rel(fx_sheet_p), "sha256": "PENDING_FX_SHEET"})

    fx_sheet_p = ART_M7 / "captures" / "m7_hazards_vfx_contact_sheet.png"
    fx_sheet.save_png(fx_sheet_p)
    fx_sheet_sha = sha256_file(fx_sheet_p)
    for sb in slot_bindings:
        if sb["sha256"] == "PENDING_FX_SHEET":
            sb["sha256"] = fx_sheet_sha

    # Self-check icon & hazard/VFX uniqueness
    assert len(icon_assets) == 27 and len({x["png256_sha256"] for x in icon_assets}) == 27, "Duplicate 256px item icon!"
    assert len({x["svg_sha256"] for x in icon_assets}) == 27, "Duplicate SVG item icon!"
    assert len(vfx_hazard_assets) == 14 and len({x["source_sha256"] for x in vfx_hazard_assets}) == 14, "Duplicate hazard/VFX SVG!"

    cap_fx = {
        "title": "M7 Hazards (10) & VFX (4) Reduced-Motion Contact Sheet",
        "path": to_posix_rel(fx_sheet_p),
        "sha256": fx_sheet_sha,
        "bytes": fx_sheet_p.stat().st_size,
        "resolution": [1280, 720],
    }

    neg_glbs = export_negative_glbs()
    total_s = round(time.perf_counter() - t0, 3)

    assert len(slot_bindings) == 652, f"Expected 652 WP-M7-ART slots, got {len(slot_bindings)}"

    manifest = {
        "schema_version": "1.0",
        "work_package": "WP-M7-ART",
        "milestone": "M7",
        "tool": f"Blender {bpy.app.version_string}",
        "treatment": "D-35 Treatment A (Abandoned industrial frontier)",
        "d33_budget_profile": "M5_REFERENCE_BUDGET_v1.0",
        "original_rights": "100% original procedural 3D meshes, icons, PBR textures, hazards, and VFX; $0 external spend; zero third-party assets",
        "external_spend_usd": 0,
        "public_release_authorized": False,
        "total_bundles": len(m7_art_bundles),
        "total_deliverable_slots": len(slot_bindings),
        "total_wall_seconds": total_s,
        "glb_assets": glb_assets,
        "icon_assets": icon_assets,
        "vfx_hazard_assets": vfx_hazard_assets,
        "captures": [cap_machines, cap_structures, cap_vehicles_fauna, cap_world, cap_fx],
        "negative_fixtures": neg_glbs,
        "deliverable_slot_bindings": slot_bindings,
    }
    m_path = ART_M7 / "m7-art-manifest.v1.0.json"
    write_lf_json(m_path, manifest)
    print(
        json.dumps(
            {
                "status": "GENERATED",
                "total_bundles": manifest["total_bundles"],
                "total_deliverable_slots": manifest["total_deliverable_slots"],
                "glb_assets": len(glb_assets),
                "icon_assets": len(icon_assets),
                "vfx_hazard_assets": len(vfx_hazard_assets),
                "total_wall_seconds": total_s,
                "manifest_sha256": sha256_file(m_path),
            },
            indent=2,
        )
    )


if __name__ == "__main__":
    main()
