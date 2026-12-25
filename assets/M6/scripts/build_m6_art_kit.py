#!/usr/bin/env python3
"""Wild Fusion — Milestone M6 (WP-M6-ART)
Original $0 Blender 4.0.2 + Pillow asset production pipeline covering all 44 WP-M6-ART bundles
and all 222 exact canonical deliverable slots (D-35 Treatment A, D-33 M5_REFERENCE_BUDGET_v1.0):
  - 12 item icons (M6A-001..012, 36 slots): SVG source + 256px RGBA PNG + 64px/32px variants
  - 5 machines (M6A-013, 015, 017, 019, 021, 45 slots, skipping .08 owned by WP-M6-AUDIO)
  - 7 structures (M6A-023..029, 49 slots)
  - 1 biome + 6 deposits + 2 POIs + 2 tools + 1 character (M6A-030..040, M6A-073, 60 slots)
  - 8 VFX bundles (M6A-065..072, 32 slots): SVG source + runtime FX + reduced-motion fallback
  - 2 negative-control GLB fixtures (missing_socket.glb, over_budget.glb)
  - 3 real Cycles 1280x720 kit-sheet renders + 1 VFX contact sheet

Usage:
  blender --background --python assets/M6/scripts/build_m6_art_kit.py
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
from mathutils import Euler, Vector

ROOT = Path(__file__).resolve().parents[3]
ART_M6 = ROOT / "assets" / "M6"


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

PALETTE = {
    "slate_steel": "#263238",
    "weathered_sage": "#78836A",
    "amber_accent": "#C6A56D",
    "slate_concrete": "#C9C5B8",
    "terrace_ground": "#626E58",
    "basalt_rock": "#3A4240",
    "timber_brown": "#6D4C3D",
    "copper_ore": "#B86B43",
    "iron_ore": "#5D6970",
    "coal_dark": "#222629",
    "scrap_rust": "#8C5239",
    "active_glow": "#F5A623",
    "fault_glow": "#FF3B1F",
    "worker_jacket": "#B88446",
}


def hex_to_linear(hx: str) -> tuple[float, float, float, float]:
    hx = hx.lstrip("#")
    rgb = [int(hx[i : i + 2], 16) / 255.0 for i in (0, 2, 4)]
    lin = [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in rgb]
    return (lin[0], lin[1], lin[2], 1.0)


def hex_to_rgba(hx: str, alpha: int = 255) -> tuple[int, int, int, int]:
    hx = hx.lstrip("#")
    return (int(hx[0:2], 16), int(hx[2:4], 16), int(hx[4:6], 16), alpha)


def sha256_file(p: Path) -> str:
    h = hashlib.sha256()
    with p.open("rb") as f:
        while chunk := f.read(65536):
            h.update(chunk)
    return h.hexdigest()


def reset_scene() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.preferences.filepaths.save_version = 0
    scene = bpy.context.scene
    scene.unit_settings.system = "METRIC"
    scene.unit_settings.scale_length = 1.0


def make_material(name: str, hex_color: str, metallic: float = 0.2, roughness: float = 0.6, emission_hex: str | None = None, emission_strength: float = 0.0) -> bpy.types.Material:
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
    return mat


def add_box(bm: bmesh.types.BMesh, center: tuple[float, float, float], size: tuple[float, float, float], mat_idx: int = 0, rot: tuple[float, float, float] = (0.0, 0.0, 0.0)) -> None:
    tmp = bmesh.new()
    bmesh.ops.create_cube(tmp, size=1.0)
    for v in tmp.verts:
        v.co.x *= size[0]
        v.co.y *= size[1]
        v.co.z *= size[2]
    if any(abs(a) > 1e-6 for a in rot):
        bmesh.ops.transform(tmp, matrix=Euler(rot, "XYZ").to_matrix().to_4x4(), verts=tmp.verts)
    for v in tmp.verts:
        v.co.x += center[0]
        v.co.y += center[1]
        v.co.z += center[2]
    vmap = [bm.verts.new(v.co) for v in tmp.verts]
    for f in tmp.faces:
        nf = bm.faces.new([vmap[v.index] for v in f.verts])
        nf.material_index = mat_idx
    tmp.free()


def add_cyl(bm: bmesh.types.BMesh, center: tuple[float, float, float], radius: float, depth: float, segs: int = 12, mat_idx: int = 0, rot: tuple[float, float, float] = (0.0, 0.0, 0.0)) -> None:
    tmp = bmesh.new()
    bmesh.ops.create_cone(tmp, cap_ends=True, cap_tris=False, segments=segs, radius1=radius, radius2=radius, depth=depth)
    if any(abs(a) > 1e-6 for a in rot):
        bmesh.ops.transform(tmp, matrix=Euler(rot, "XYZ").to_matrix().to_4x4(), verts=tmp.verts)
    for v in tmp.verts:
        v.co.x += center[0]
        v.co.y += center[1]
        v.co.z += center[2]
    vmap = [bm.verts.new(v.co) for v in tmp.verts]
    for f in tmp.faces:
        nf = bm.faces.new([vmap[v.index] for v in f.verts])
        nf.material_index = mat_idx
    tmp.free()


def add_cone(bm: bmesh.types.BMesh, center: tuple[float, float, float], r1: float, r2: float, depth: float, segs: int = 10, mat_idx: int = 0) -> None:
    tmp = bmesh.new()
    bmesh.ops.create_cone(tmp, cap_ends=True, cap_tris=False, segments=segs, radius1=r1, radius2=r2, depth=depth)
    for v in tmp.verts:
        v.co.x += center[0]
        v.co.y += center[1]
        v.co.z += center[2]
    vmap = [bm.verts.new(v.co) for v in tmp.verts]
    for f in tmp.faces:
        nf = bm.faces.new([vmap[v.index] for v in f.verts])
        nf.material_index = mat_idx
    tmp.free()


def bm_to_obj(name: str, bm: bmesh.types.BMesh, mats: list[bpy.types.Material]) -> bpy.types.Object:
    bmesh.ops.triangulate(bm, faces=bm.faces)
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


def build_asset_geometry(slug: str, prefix: str = "") -> dict:
    """Build original Treatment A LOD0, LOD1, LOD2, COL meshes and sockets for any M6 3D asset."""
    m_steel = make_material(f"{prefix}Steel", PALETTE["slate_steel"], metallic=0.75, roughness=0.45)
    m_sage = make_material(f"{prefix}Sage", PALETTE["weathered_sage"], metallic=0.25, roughness=0.55)
    m_amber = make_material(f"{prefix}Amber", PALETTE["amber_accent"], metallic=0.35, roughness=0.4)
    m_glow = make_material(f"{prefix}Glow", PALETTE["active_glow"], metallic=0.0, roughness=0.3, emission_hex=PALETTE["active_glow"], emission_strength=3.5)

    mats = [m_steel, m_sage, m_amber, m_glow]
    bm0 = bmesh.new()
    bm1 = bmesh.new()
    bm2 = bmesh.new()
    bm_col = bmesh.new()
    sockets: list[tuple[str, tuple[float, float, float]]] = [("SOCKET_ANCHOR_0", (0.0, 0.0, 0.0))]

    if slug == "machine_workbench":
        add_box(bm0, (0, 0, 0.9), (2.0, 1.0, 0.14), 2)
        for sx in (-0.85, 0.85):
            for sy in (-0.4, 0.4):
                add_box(bm0, (sx, sy, 0.45), (0.12, 0.12, 0.9), 0)
        add_box(bm0, (0, 0.45, 1.35), (1.9, 0.08, 0.85), 1)
        add_box(bm0, (-0.55, 0, 1.05), (0.35, 0.28, 0.22), 0)
        add_box(bm0, (0.65, 0.35, 1.65), (0.2, 0.12, 0.12), 3)
        add_box(bm1, (0, 0, 0.85), (2.0, 1.0, 1.6), 1)
        add_box(bm2, (0, 0, 0.75), (2.0, 1.0, 1.5), 0)
        add_box(bm_col, (0, 0, 0.85), (2.0, 1.0, 1.7), 0)
        sockets += [("SOCKET_INTERACT_0", (0.0, -0.7, 0.9)), ("BEACON_STATE", (0.65, 0.35, 1.75))]

    elif slug == "machine_smelter":
        add_box(bm0, (0, 0, 0.2), (2.2, 2.2, 0.4), 0)
        add_cyl(bm0, (0, 0, 1.3), 0.92, 1.8, 16, 1)
        add_cyl(bm0, (0.4, 0.2, 2.75), 0.32, 1.4, 12, 0)
        add_box(bm0, (0, -0.88, 0.95), (0.9, 0.22, 0.75), 3)
        add_box(bm0, (-0.95, 0, 0.8), (0.4, 0.55, 0.5), 2)
        add_box(bm0, (0.95, 0, 0.8), (0.4, 0.55, 0.5), 2)
        add_cyl(bm1, (0, 0, 1.4), 0.95, 2.8, 8, 1)
        add_box(bm2, (0, 0, 1.4), (2.0, 2.0, 2.8), 0)
        add_box(bm_col, (0, 0, 1.6), (2.2, 2.2, 3.2), 0)
        sockets += [("SOCKET_INPUT_0", (-1.15, 0.0, 0.8)), ("SOCKET_OUTPUT_0", (1.15, 0.0, 0.8)), ("BEACON_STATE", (0.4, 0.2, 3.5))]

    elif slug == "machine_generator":
        add_box(bm0, (0, 0, 0.18), (2.4, 1.6, 0.36), 0)
        add_cyl(bm0, (-0.35, 0, 1.05), 0.62, 1.5, 16, 1, (0, math.pi / 2, 0))
        add_box(bm0, (0.68, 0, 0.95), (0.75, 1.1, 1.15), 2)
        add_cyl(bm0, (-0.8, 0.45, 1.85), 0.16, 0.95, 10, 0)
        add_box(bm0, (0.68, 0, 1.65), (0.26, 0.26, 0.22), 3)
        add_box(bm1, (0, 0, 1.0), (2.4, 1.6, 1.9), 1)
        add_box(bm2, (0, 0, 0.95), (2.4, 1.6, 1.8), 0)
        add_box(bm_col, (0, 0, 1.1), (2.4, 1.6, 2.2), 0)
        sockets += [("SOCKET_FUEL_0", (-1.2, 0.0, 0.8)), ("SOCKET_POWER_0", (0.68, 0.0, 1.8)), ("BEACON_STATE", (0.68, 0.0, 1.85))]

    elif slug == "machine_extractor":
        add_box(bm0, (0, 0, 0.22), (2.2, 2.2, 0.44), 0)
        for sx in (-0.85, 0.85):
            add_box(bm0, (sx, 0, 1.7), (0.22, 0.3, 2.7), 1)
        add_box(bm0, (0, 0, 3.05), (2.0, 0.55, 0.32), 2)
        add_cyl(bm0, (0, 0, 1.45), 0.28, 2.4, 14, 0)
        add_cone(bm0, (0, 0, 0.25), 0.42, 0.06, 0.55, 12, 2)
        add_box(bm0, (0, 0, 3.32), (0.3, 0.3, 0.22), 3)
        add_box(bm1, (0, 0, 1.65), (2.2, 2.2, 3.3), 1)
        add_box(bm2, (0, 0, 1.6), (2.1, 2.1, 3.2), 0)
        add_box(bm_col, (0, 0, 1.7), (2.2, 2.2, 3.4), 0)
        sockets += [("SOCKET_OUTPUT_0", (1.15, 0.0, 0.7)), ("SOCKET_POWER_0", (-1.0, 0.0, 2.8)), ("BEACON_STATE", (0.0, 0.0, 3.45))]

    elif slug == "machine_assembler":
        add_box(bm0, (0, 0, 0.22), (2.8, 2.2, 0.44), 0)
        add_box(bm0, (-0.95, 0, 1.15), (0.75, 1.8, 1.45), 1)
        add_box(bm0, (0.95, 0, 1.15), (0.75, 1.8, 1.45), 1)
        add_box(bm0, (0, 0, 1.85), (2.6, 1.9, 0.35), 2)
        add_cyl(bm0, (0, 0, 1.25), 0.28, 0.9, 12, 0)
        add_box(bm0, (0, -0.75, 2.1), (0.38, 0.22, 0.22), 3)
        add_box(bm1, (0, 0, 1.1), (2.8, 2.2, 2.1), 1)
        add_box(bm2, (0, 0, 1.05), (2.8, 2.2, 2.0), 0)
        add_box(bm_col, (0, 0, 1.15), (2.8, 2.2, 2.3), 0)
        sockets += [("SOCKET_INPUT_0", (-1.4, -0.4, 0.8)), ("SOCKET_INPUT_1", (-1.4, 0.4, 0.8)), ("SOCKET_OUTPUT_0", (1.4, 0.0, 0.8)), ("SOCKET_POWER_0", (0.0, 0.9, 2.0)), ("BEACON_STATE", (0.0, -0.75, 2.25))]

    elif slug == "build_foundation":
        m_conc = make_material(f"{prefix}Concrete", PALETTE["slate_concrete"], metallic=0.05, roughness=0.82)
        mats[1] = m_conc
        add_box(bm0, (0, 0, 0.2), (2.0, 2.0, 0.4), 1)
        add_box(bm0, (0, 0, 0.41), (1.96, 1.96, 0.04), 0)
        add_box(bm1, (0, 0, 0.2), (2.0, 2.0, 0.42), 1)
        add_box(bm2, (0, 0, 0.2), (2.0, 2.0, 0.42), 0)
        add_box(bm_col, (0, 0, 0.21), (2.0, 2.0, 0.42), 0)
        sockets += [("SOCKET_GRID_NORTH", (0, 1.0, 0.42)), ("SOCKET_GRID_EAST", (1.0, 0, 0.42)), ("SOCKET_TOP", (0, 0, 0.42))]

    elif slug == "build_wall":
        add_box(bm0, (0, 0, 1.5), (2.0, 0.22, 3.0), 1)
        add_box(bm0, (-0.92, 0, 1.5), (0.16, 0.28, 3.0), 0)
        add_box(bm0, (0.92, 0, 1.5), (0.16, 0.28, 3.0), 0)
        add_box(bm0, (0, 0, 1.5), (1.84, 0.26, 0.14), 2)
        add_box(bm1, (0, 0, 1.5), (2.0, 0.24, 3.0), 1)
        add_box(bm2, (0, 0, 1.5), (2.0, 0.24, 3.0), 0)
        add_box(bm_col, (0, 0, 1.5), (2.0, 0.26, 3.0), 0)
        sockets += [("SOCKET_WALL_TOP", (0, 0, 3.0)), ("SOCKET_WALL_EAST", (1.0, 0, 0))]

    elif slug == "build_opening":
        add_box(bm0, (-0.75, 0, 1.5), (0.5, 0.24, 3.0), 1)
        add_box(bm0, (0.75, 0, 1.5), (0.5, 0.24, 3.0), 1)
        add_box(bm0, (0, 0, 2.65), (1.0, 0.26, 0.7), 2)
        add_box(bm1, (0, 0, 1.5), (2.0, 0.24, 3.0), 1)
        add_box(bm2, (0, 0, 1.5), (2.0, 0.24, 3.0), 0)
        add_box(bm_col, (-0.75, 0, 1.5), (0.5, 0.26, 3.0), 0)
        add_box(bm_col, (0.75, 0, 1.5), (0.5, 0.26, 3.0), 0)
        sockets += [("SOCKET_DOOR_CENTER", (0, 0, 0)), ("SOCKET_WALL_TOP", (0, 0, 3.0))]

    elif slug == "build_storage":
        add_box(bm0, (0, 0, 0.55), (1.6, 1.1, 1.1), 1)
        add_box(bm0, (0, 0, 1.14), (1.66, 1.16, 0.1), 2)
        add_box(bm0, (0, -0.57, 0.85), (0.36, 0.08, 0.24), 0)
        add_box(bm1, (0, 0, 0.58), (1.64, 1.14, 1.16), 1)
        add_box(bm2, (0, 0, 0.58), (1.64, 1.14, 1.16), 0)
        add_box(bm_col, (0, 0, 0.6), (1.66, 1.16, 1.2), 0)
        sockets += [("SOCKET_INPUT_0", (-0.82, 0, 0.6)), ("SOCKET_OUTPUT_0", (0.82, 0, 0.6))]

    elif slug == "build_power_node":
        add_box(bm0, (0, 0, 0.16), (0.7, 0.7, 0.32), 0)
        add_cyl(bm0, (0, 0, 1.8), 0.1, 3.2, 10, 0)
        add_box(bm0, (0, 0, 3.15), (1.1, 0.14, 0.14), 2)
        add_cyl(bm0, (-0.42, 0, 3.3), 0.08, 0.22, 8, 3)
        add_cyl(bm0, (0.42, 0, 3.3), 0.08, 0.22, 8, 3)
        add_cyl(bm1, (0, 0, 1.7), 0.14, 3.4, 6, 0)
        add_box(bm2, (0, 0, 1.7), (0.3, 0.3, 3.4), 0)
        add_box(bm_col, (0, 0, 1.7), (0.7, 0.7, 3.4), 0)
        sockets += [("SOCKET_CABLE_0", (-0.42, 0, 3.35)), ("SOCKET_CABLE_1", (0.42, 0, 3.35))]

    elif slug == "build_conveyor":
        add_box(bm0, (0, 0, 0.55), (2.0, 0.85, 0.16), 0)
        add_box(bm0, (0, -0.45, 0.66), (2.0, 0.08, 0.24), 2)
        add_box(bm0, (0, 0.45, 0.66), (2.0, 0.08, 0.24), 2)
        for rx in (-0.75, -0.25, 0.25, 0.75):
            add_cyl(bm0, (rx, 0, 0.64), 0.06, 0.78, 8, 1, (math.pi / 2, 0, 0))
        for lx in (-0.8, 0.8):
            add_box(bm0, (lx, 0, 0.26), (0.12, 0.8, 0.52), 0)
        add_box(bm1, (0, 0, 0.42), (2.0, 0.92, 0.8), 1)
        add_box(bm2, (0, 0, 0.42), (2.0, 0.92, 0.8), 0)
        add_box(bm_col, (0, 0, 0.45), (2.0, 0.94, 0.85), 0)
        sockets += [("SOCKET_BELT_IN", (-1.0, 0, 0.64)), ("SOCKET_BELT_OUT", (1.0, 0, 0.64))]

    elif slug == "build_obstacle":
        add_box(bm0, (0, 0, 0.55), (2.0, 0.55, 1.1), 0)
        add_box(bm0, (0, 0, 0.95), (2.04, 0.6, 0.16), 2)
        for px in (-0.7, 0.0, 0.7):
            add_box(bm0, (px, -0.3, 0.55), (0.14, 0.18, 1.05), 1, (0.28, 0, 0))
        add_box(bm1, (0, 0, 0.55), (2.0, 0.65, 1.1), 0)
        add_box(bm2, (0, 0, 0.55), (2.0, 0.65, 1.1), 0)
        add_box(bm_col, (0, 0, 0.55), (2.04, 0.72, 1.12), 0)
        sockets += [("SOCKET_REPAIR_0", (0, 0.4, 0.6))]

    elif slug == "biome_temperate_forest":
        m_g = make_material(f"{prefix}ForestGround", PALETTE["terrace_ground"], metallic=0.0, roughness=0.92)
        m_t = make_material(f"{prefix}Trunk", PALETTE["timber_brown"], metallic=0.0, roughness=0.88)
        mats[0], mats[2] = m_g, m_t
        add_box(bm0, (0, 0, -0.15), (6.0, 6.0, 0.3), 0)
        for tx, ty in ((-1.8, 1.5), (1.9, 1.6), (-1.4, -1.6)):
            add_cyl(bm0, (tx, ty, 1.2), 0.18, 2.4, 8, 2)
            add_cone(bm0, (tx, ty, 2.7), 0.95, 0.1, 1.8, 8, 1)
        add_box(bm1, (0, 0, 0.5), (6.0, 6.0, 1.2), 0)
        add_box(bm2, (0, 0, 0.0), (6.0, 6.0, 0.3), 0)
        add_box(bm_col, (0, 0, -0.15), (6.0, 6.0, 0.3), 0)
        sockets += [("SOCKET_SPAWN_PAD", (0, 0, 0.02))]

    elif slug.startswith("deposit_"):
        col_map = {
            "deposit_wood": PALETTE["timber_brown"],
            "deposit_stone": PALETTE["basalt_rock"],
            "deposit_iron_ore": PALETTE["iron_ore"],
            "deposit_copper_ore": PALETTE["copper_ore"],
            "deposit_coal": PALETTE["coal_dark"],
            "deposit_scrap": PALETTE["scrap_rust"],
        }
        m_dep = make_material(f"{prefix}DepMat", col_map[slug], metallic=0.45 if "ore" in slug or "scrap" in slug else 0.05, roughness=0.72)
        mats[0] = m_dep
        if slug == "deposit_wood":
            add_cyl(bm0, (0, 0, 1.4), 0.22, 2.8, 10, 0)
            add_cone(bm0, (0, 0, 2.8), 1.05, 0.12, 1.9, 10, 1)
            add_cone(bm0, (0, 0, 3.8), 0.72, 0.08, 1.3, 10, 1)
        else:
            add_cone(bm0, (0, 0, 0.55), 1.1, 0.55, 1.1, 8, 0)
            add_box(bm0, (0.45, -0.3, 0.42), (0.7, 0.65, 0.8), 2, (0.2, 0.3, 0.4))
            add_box(bm0, (-0.42, 0.32, 0.36), (0.65, 0.6, 0.7), 0, (-0.25, 0.15, 0.6))
        add_cone(bm1, (0, 0, 0.6), 1.1, 0.3, 1.2, 6, 0)
        add_box(bm2, (0, 0, 0.5), (1.8, 1.8, 1.0), 0)
        add_box(bm_col, (0, 0, 0.6), (1.9, 1.9, 1.2), 0)
        sockets += [("SOCKET_EXTRACTOR_MOUNT", (0, 0, 0.05)), ("SOCKET_GATHER_HIT", (0, -0.8, 0.7))]

    elif slug == "poi_salvage_wreck":
        m_r = make_material(f"{prefix}Rust", PALETTE["scrap_rust"], metallic=0.6, roughness=0.78)
        mats[2] = m_r
        add_box(bm0, (0, 0, 0.7), (3.2, 1.7, 1.2), 2, (0.08, -0.14, 0.25))
        add_cyl(bm0, (-1.1, 0.5, 0.6), 0.45, 1.2, 10, 0, (0, 1.2, 0.4))
        add_box(bm0, (1.2, -0.4, 0.35), (1.1, 0.9, 0.55), 1, (0, 0, -0.5))
        add_box(bm1, (0, 0, 0.65), (3.4, 1.9, 1.3), 2)
        add_box(bm2, (0, 0, 0.6), (3.4, 1.9, 1.2), 0)
        add_box(bm_col, (0, 0, 0.7), (3.5, 2.0, 1.4), 0)
        sockets += [("SOCKET_SALVAGE_0", (0, -1.1, 0.5))]

    elif slug == "poi_survey_landmark":
        # Silent Relay Tower silhouette — readable from 180-450m
        add_box(bm0, (0, 0, 0.35), (2.4, 2.4, 0.7), 0)
        add_cone(bm0, (0, 0, 3.8), 0.95, 0.28, 6.4, 8, 1)
        add_box(bm0, (0, 0, 6.8), (1.6, 0.2, 0.22), 2)
        add_cyl(bm0, (0, 0, 7.3), 0.18, 0.7, 10, 3)
        add_cone(bm1, (0, 0, 3.8), 1.0, 0.3, 7.2, 6, 1)
        add_box(bm2, (0, 0, 3.6), (1.4, 1.4, 7.2), 0)
        add_box(bm_col, (0, 0, 3.6), (2.4, 2.4, 7.2), 0)
        sockets += [("LANDMARK_RELAY_TOWER", (0, 0, 7.6))]

    elif slug in ("equipment_gather_tool", "equipment_repair_tool"):
        add_cyl(bm0, (0, 0, 0.32), 0.032, 0.64, 10, 0)
        if slug == "equipment_gather_tool":
            add_box(bm0, (0, 0, 0.64), (0.34, 0.07, 0.09), 2)
            add_cone(bm0, (0.2, 0, 0.64), 0.045, 0.01, 0.12, 8, 0)
        else:
            add_box(bm0, (0, 0, 0.62), (0.18, 0.22, 0.12), 1)
            add_cyl(bm0, (0, 0.14, 0.62), 0.03, 0.12, 8, 3, (math.pi / 2, 0, 0))
        add_box(bm1, (0, 0, 0.35), (0.35, 0.15, 0.7), 2)
        add_box(bm2, (0, 0, 0.35), (0.35, 0.15, 0.7), 0)
        add_box(bm_col, (0, 0, 0.35), (0.36, 0.22, 0.72), 0)
        sockets += [("SOCKET_HAND_GRIP", (0, 0, 0.15)), ("SOCKET_TOOL_TIP", (0, 0, 0.68))]

    elif slug == "character_frontier_worker":
        # 1.75 m tall original modular frontier worker silhouette
        m_j = make_material(f"{prefix}Jacket", PALETTE["worker_jacket"], metallic=0.05, roughness=0.72)
        mats[2] = m_j
        # Boots + legs
        add_box(bm0, (-0.14, 0, 0.42), (0.16, 0.2, 0.84), 0)
        add_box(bm0, (0.14, 0, 0.42), (0.16, 0.2, 0.84), 0)
        # Torso + field backpack
        add_box(bm0, (0, 0, 1.12), (0.44, 0.26, 0.56), 2)
        add_box(bm0, (0, 0.19, 1.16), (0.34, 0.16, 0.42), 1)
        # Arms
        add_box(bm0, (-0.31, 0, 1.08), (0.13, 0.14, 0.54), 2)
        add_box(bm0, (0.31, 0, 1.08), (0.13, 0.14, 0.54), 2)
        # Helmeted head + visor beacon (top = 1.75 m)
        add_cyl(bm0, (0, 0, 1.59), 0.14, 0.3, 12, 1)
        add_box(bm0, (0, -0.12, 1.61), (0.2, 0.06, 0.08), 3)
        add_box(bm1, (0, 0, 0.875), (0.58, 0.38, 1.75), 2)
        add_box(bm2, (0, 0, 0.875), (0.56, 0.36, 1.75), 0)
        add_box(bm_col, (0, 0, 0.875), (0.6, 0.4, 1.75), 0)
        sockets += [("SOCKET_RIGHT_HAND", (0.34, -0.1, 0.82)), ("SOCKET_EYE_CAMERA", (0.0, -0.12, 1.62))]

    lod0 = bm_to_obj(f"{prefix}{slug}_LOD0", bm0, mats)
    lod1 = bm_to_obj(f"{prefix}{slug}_LOD1", bm1, mats)
    lod2 = bm_to_obj(f"{prefix}{slug}_LOD2", bm2, mats)
    col = bm_to_obj(f"{prefix}{slug}_COL", bm_col, [m_steel])
    sock_objs = [add_socket(f"{prefix}{sn}", sloc) for sn, sloc in sockets]
    return {
        "lod0": lod0,
        "lod1": lod1,
        "lod2": lod2,
        "col": col,
        "sockets": sockets,
        "objects": [lod0, lod1, lod2, col] + sock_objs,
        "lod0_tris": len(lod0.data.polygons),
        "lod1_tris": len(lod1.data.polygons),
        "lod2_tris": len(lod2.data.polygons),
        "materials": len(mats),
    }


def export_blend_and_glb(slug: str, blend_path: Path, glb_path: Path, category: str) -> dict:
    reset_scene()
    info = build_asset_geometry(slug)
    blend_path.parent.mkdir(parents=True, exist_ok=True)
    glb_path.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=str(blend_path), compress=True)
    bpy.ops.export_scene.gltf(
        filepath=str(glb_path),
        export_format="GLB",
        export_materials="EXPORT",
        export_extras=True,
    )
    return {
        "slug": slug,
        "category": category,
        "blend": str(blend_path.relative_to(ROOT)),
        "blend_sha256": sha256_file(blend_path),
        "glb": str(glb_path.relative_to(ROOT)),
        "glb_sha256": sha256_file(glb_path),
        "lod0_tris": info["lod0_tris"],
        "lod1_tris": info["lod1_tris"],
        "lod2_tris": info["lod2_tris"],
        "materials": info["materials"],
        "sockets": [s[0] for s in info["sockets"]],
    }


def generate_icon_bundle(svg_path: Path, png256_path: Path, png64_path: Path, png32_path: Path, label: str, fg_hex: str, accent_hex: str, shape: str) -> None:
    svg_path.parent.mkdir(parents=True, exist_ok=True)
    png256_path.parent.mkdir(parents=True, exist_ok=True)
    png64_path.parent.mkdir(parents=True, exist_ok=True)
    png32_path.parent.mkdir(parents=True, exist_ok=True)

    svg_shapes = {
        "hex": f'<polygon points="128,28 214,78 214,178 128,228 42,178 42,78" fill="{fg_hex}" stroke="{accent_hex}" stroke-width="10"/>',
        "diamond": f'<polygon points="128,24 232,128 128,232 24,128" fill="{fg_hex}" stroke="{accent_hex}" stroke-width="10"/>',
        "bar": f'<rect x="34" y="64" width="188" height="128" rx="18" fill="{fg_hex}" stroke="{accent_hex}" stroke-width="10"/>',
        "gear": f'<circle cx="128" cy="128" r="82" fill="{fg_hex}" stroke="{accent_hex}" stroke-width="14"/><circle cx="128" cy="128" r="32" fill="#182024"/>',
    }
    svg = (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256" viewBox="0 0 256 256">\n'
        f'  <rect width="256" height="256" rx="28" fill="#182024"/>\n'
        f'  {svg_shapes.get(shape, svg_shapes["hex"])}\n'
        f'  <text x="128" y="246" font-family="monospace" font-size="20" text-anchor="middle" fill="#EAE6DC">{label}</text>\n'
        f'</svg>\n'
    )
    svg_path.write_text(svg, encoding="utf-8")

    cv = RgbaCanvas(256, 256, (24, 32, 36, 255))
    fg = hex_to_rgba(fg_hex)
    ac = hex_to_rgba(accent_hex)
    cv.stroke_rect(8, 8, 247, 247, ac, width=6)
    if shape == "hex":
        cv.fill_poly([(128, 34), (210, 82), (210, 174), (128, 222), (46, 174), (46, 82)], fg)
    elif shape == "diamond":
        cv.fill_poly([(128, 30), (226, 128), (128, 226), (30, 128)], fg)
    elif shape == "bar":
        cv.fill_rect(38, 68, 218, 188, fg)
        cv.stroke_rect(38, 68, 218, 188, ac, width=6)
        cv.fill_rect(54, 124, 202, 132, ac)
    else:
        cv.fill_circle(128, 128, 84, fg)
        cv.stroke_circle(128, 128, 84, 10, ac)
        cv.fill_circle(128, 128, 32, (24, 32, 36, 255))
    cv.save_png(png256_path)
    cv.downsample(64, 64).save_png(png64_path)
    cv.downsample(32, 32).save_png(png32_path)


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
    for k in range(16, 120, 20):
        cv.fill_rect(k, 8, k + 2, 118, st)
    cv.save_png(out_png)


def render_kit_sheet(title: str, slugs: list[str], out_png: Path, cam_loc: tuple[float, float, float], cam_target: tuple[float, float, float], spacing: float = 3.2) -> dict:
    reset_scene()
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = 12
    scene.cycles.use_denoising = False
    scene.render.resolution_x = 1280
    scene.render.resolution_y = 720
    scene.render.image_settings.file_format = "PNG"

    world = bpy.data.worlds.new("KitWorld")
    scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes.get("Background")
    bg.inputs["Color"].default_value = (0.14, 0.19, 0.23, 1.0)
    bg.inputs["Strength"].default_value = 1.0

    # Ground pad
    bm_g = bmesh.new()
    add_box(bm_g, (0, 0, -0.15), (36.0, 24.0, 0.3), 0)
    m_pad = make_material("PadGround", PALETTE["terrace_ground"], metallic=0.0, roughness=0.92)
    bm_to_obj("KitGroundPad", bm_g, [m_pad])

    cols = min(len(slugs), 4)
    for idx, sl in enumerate(slugs):
        row = idx // cols
        col = idx % cols
        ox = (col - (cols - 1) / 2.0) * spacing
        oy = row * (spacing + 1.2)
        info = build_asset_geometry(sl, prefix=f"K{idx}_")
        info["lod1"].hide_render = True
        info["lod2"].hide_render = True
        info["col"].hide_render = True
        parent = bpy.data.objects.new(f"Root_{idx}_{sl}", None)
        bpy.context.collection.objects.link(parent)
        parent.location = (ox, oy, 0.0)
        for o in info["objects"]:
            o.parent = parent

    # Lights + Camera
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
    cd.lens = 30.0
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
        "path": str(out_png.relative_to(ROOT)),
        "sha256": sha256_file(out_png),
        "bytes": out_png.stat().st_size,
        "resolution": [1280, 720],
        "render_seconds": round(time.perf_counter() - t0, 3),
    }


def export_negative_glbs() -> list[dict]:
    neg_dir = ART_M6 / "negative-fixtures"
    neg_dir.mkdir(parents=True, exist_ok=True)
    out = []

    # 1. missing_socket.glb
    reset_scene()
    m0 = make_material("NegSteel", PALETTE["slate_steel"])
    bm = bmesh.new()
    add_box(bm, (0, 0, 1.0), (2.0, 2.0, 2.0), 0)
    bm_to_obj("neg_machine_LOD0", bm, [m0])
    p1 = neg_dir / "missing_socket.glb"
    bpy.ops.export_scene.gltf(filepath=str(p1), export_format="GLB")
    out.append({"path": str(p1.relative_to(ROOT)), "sha256": sha256_file(p1), "expected_rejection": "MISSING_REQUIRED_SOCKET"})

    # 2. over_budget.glb (> 6000 tris hero_machine ceiling -> 9024 tris)
    reset_scene()
    m1 = make_material("NegOver", PALETTE["amber_accent"])
    bm2 = bmesh.new()
    bmesh.ops.create_uvsphere(bm2, u_segments=96, v_segments=48, radius=1.0)
    bm_to_obj("neg_overbudget_LOD0", bm2, [m1])
    add_socket("SOCKET_ANCHOR_0", (0, 0, 0))
    p2 = neg_dir / "over_budget.glb"
    bpy.ops.export_scene.gltf(filepath=str(p2), export_format="GLB")
    out.append({"path": str(p2.relative_to(ROOT)), "sha256": sha256_file(p2), "expected_rejection": "EXCEEDS_D33_TRIANGLE_BUDGET"})
    return out


def main() -> None:
    t0 = time.perf_counter()
    ac = json.loads((ROOT / "planning" / "m6-acceptance-coverage.v0.1.json").read_text(encoding="utf-8"))
    art_groups = [g for g in ac["asset_groups"] if g["owner"] == "WP-M6-ART"]

    slot_bindings: list[dict] = []
    glb_assets: list[dict] = []
    icon_assets: list[dict] = []
    vfx_assets: list[dict] = []

    icon_palette = {
        "resource.wood": (PALETTE["timber_brown"], PALETTE["amber_accent"], "bar"),
        "resource.stone": (PALETTE["basalt_rock"], PALETTE["slate_concrete"], "hex"),
        "resource.iron_ore": (PALETTE["iron_ore"], PALETTE["slate_concrete"], "diamond"),
        "resource.copper_ore": (PALETTE["copper_ore"], PALETTE["amber_accent"], "diamond"),
        "resource.coal": (PALETTE["coal_dark"], PALETTE["amber_accent"], "hex"),
        "resource.scrap": (PALETTE["scrap_rust"], PALETTE["amber_accent"], "gear"),
        "material.iron_ingot": (PALETTE["slate_concrete"], PALETTE["slate_steel"], "bar"),
        "material.copper_ingot": (PALETTE["copper_ore"], PALETTE["active_glow"], "bar"),
        "component.mechanical_parts": (PALETTE["weathered_sage"], PALETTE["amber_accent"], "gear"),
        "component.wire": (PALETTE["copper_ore"], PALETTE["active_glow"], "hex"),
        "component.basic_circuit": (PALETTE["weathered_sage"], PALETTE["active_glow"], "bar"),
        "component.conveyor_segment": (PALETTE["slate_steel"], PALETTE["amber_accent"], "bar"),
    }

    # 1. Icons (12 bundles, 36 slots)
    for g in [x for x in art_groups if x["kind"] == "icon"]:
        slug = g["target"].replace(".", "_")
        fg, ac_col, shp = icon_palette[g["target"]]
        svg_p = ART_M6 / "icons" / "sources" / f"{slug}.svg"
        p256 = ART_M6 / "icons" / "masters" / f"{slug}_256.png"
        p64 = ART_M6 / "icons" / "runtime" / f"{slug}_64.png"
        p32 = ART_M6 / "icons" / "runtime" / f"{slug}_32.png"
        generate_icon_bundle(svg_p, p256, p64, p32, g["target"], fg, ac_col, shp)
        var_meta = ART_M6 / "icons" / "runtime" / f"{slug}_variants.json"
        var_meta.write_text(json.dumps({
            "bundle_id": g["bundle"],
            "icon_64": str(p64.relative_to(ROOT)),
            "icon_64_sha256": sha256_file(p64),
            "icon_32": str(p32.relative_to(ROOT)),
            "icon_32_sha256": sha256_file(p32),
        }, indent=2) + "\n", encoding="utf-8")
        icon_assets.append({"packet_id": g["id"], "bundle": g["bundle"], "svg": str(svg_p.relative_to(ROOT)), "png256": str(p256.relative_to(ROOT)), "variants": str(var_meta.relative_to(ROOT))})
        slot_bindings.extend([
            {"slot_id": f"{g['bundle']}.deliverable.01", "path": str(svg_p.relative_to(ROOT))},
            {"slot_id": f"{g['bundle']}.deliverable.02", "path": str(p256.relative_to(ROOT))},
            {"slot_id": f"{g['bundle']}.deliverable.03", "path": str(var_meta.relative_to(ROOT))},
        ])

    # 2. Render the 3 Cycles inspection sheets up-front (short foreground row, tall background row)
    cap_machines = render_kit_sheet("M6 Machines Kit (Treatment A)", ["machine_workbench", "machine_generator", "machine_smelter", "machine_extractor", "machine_assembler"], ART_M6 / "captures" / "m6_machines_kit_sheet.png", (-6.0, -10.5, 5.4), (0.0, 1.5, 1.4), spacing=3.4)
    cap_structures = render_kit_sheet("M6 Structures Kit (Treatment A)", ["build_foundation", "build_storage", "build_conveyor", "build_obstacle", "build_wall", "build_opening", "build_power_node"], ART_M6 / "captures" / "m6_structures_kit_sheet.png", (-6.2, -11.5, 5.6), (0.0, 1.8, 1.3), spacing=3.1)
    cap_world = render_kit_sheet("M6 Biome, Deposits, POIs, Tools & Frontier Worker", ["character_frontier_worker", "deposit_stone", "deposit_iron_ore", "deposit_copper_ore", "deposit_coal", "deposit_scrap", "poi_salvage_wreck", "deposit_wood", "poi_survey_landmark"], ART_M6 / "captures" / "m6_world_and_character_sheet.png", (-7.8, -13.5, 6.4), (0.0, 3.0, 1.8), spacing=3.6)

    # 3. Machines (5 bundles, 45 slots: .01..07, .09, .10)
    for g in [x for x in art_groups if x["kind"] == "machine_bundle"]:
        slug = g["target"].replace(".", "_")
        rec = export_blend_and_glb(slug, ART_M6 / "sources" / "machines" / f"{slug}.blend", ART_M6 / "exports" / "machines" / f"{slug}.glb", "hero_machine")
        glb_assets.append(rec)

        meta_dir = ART_M6 / "metadata" / "machines"
        meta_dir.mkdir(parents=True, exist_ok=True)
        col_p = meta_dir / f"{slug}_collision.json"
        col_p.write_text(json.dumps({"bundle": g["bundle"], "collision_mesh": f"{slug}_COL", "lod0_tris": rec["lod0_tris"], "lod1_tris": rec["lod1_tris"], "lod2_tris": rec["lod2_tris"]}, indent=2) + "\n", encoding="utf-8")
        sock_p = meta_dir / f"{slug}_sockets.json"
        sock_p.write_text(json.dumps({"bundle": g["bundle"], "sockets": rec["sockets"]}, indent=2) + "\n", encoding="utf-8")
        pbr_p = ART_M6 / "textures" / "machines" / f"{slug}_pbr.png"
        generate_pbr_sheet(pbr_p, PALETTE["weathered_sage"], PALETTE["amber_accent"])
        ico_svg = ART_M6 / "icons" / "machines" / f"{slug}.svg"
        ico256 = ART_M6 / "icons" / "machines" / f"{slug}_256.png"
        ico64 = ART_M6 / "icons" / "machines" / f"{slug}_64.png"
        ico32 = ART_M6 / "icons" / "machines" / f"{slug}_32.png"
        generate_icon_bundle(ico_svg, ico256, ico64, ico32, slug, PALETTE["slate_steel"], PALETTE["amber_accent"], "gear")
        anim_p = meta_dir / f"{slug}_state_anim.json"
        anim_p.write_text(json.dumps({"bundle": g["bundle"], "states": ["idle", "running", "no_input", "output_blocked", "no_power", "disabled", "faulted"], "beacon_node": "BEACON_STATE"}, indent=2) + "\n", encoding="utf-8")
        vfx_p = meta_dir / f"{slug}_vfx_hooks.json"
        vfx_p.write_text(json.dumps({"bundle": g["bundle"], "vfx_hooks": [f"vfx.{slug.split('_')[-1]}", "vfx.power", "vfx.repair"], "reduced_motion_supported": True}, indent=2) + "\n", encoding="utf-8")

        slot_bindings.extend([
            {"slot_id": f"{g['bundle']}.deliverable.01", "path": rec["blend"]},
            {"slot_id": f"{g['bundle']}.deliverable.02", "path": rec["glb"]},
            {"slot_id": f"{g['bundle']}.deliverable.03", "path": str(col_p.relative_to(ROOT))},
            {"slot_id": f"{g['bundle']}.deliverable.04", "path": str(sock_p.relative_to(ROOT))},
            {"slot_id": f"{g['bundle']}.deliverable.05", "path": str(pbr_p.relative_to(ROOT))},
            {"slot_id": f"{g['bundle']}.deliverable.06", "path": str(ico64.relative_to(ROOT))},
            {"slot_id": f"{g['bundle']}.deliverable.07", "path": str(anim_p.relative_to(ROOT))},
            {"slot_id": f"{g['bundle']}.deliverable.09", "path": str(vfx_p.relative_to(ROOT))},
            {"slot_id": f"{g['bundle']}.deliverable.10", "path": cap_machines["path"]},
        ])

    # 4. Structures (7 bundles, 49 slots: .01..07)
    for g in [x for x in art_groups if x["kind"] == "structure_bundle"]:
        slug = g["target"].replace(".", "_")
        rec = export_blend_and_glb(slug, ART_M6 / "sources" / "structures" / f"{slug}.blend", ART_M6 / "exports" / "structures" / f"{slug}.glb", "modular_structure")
        glb_assets.append(rec)

        meta_dir = ART_M6 / "metadata" / "structures"
        meta_dir.mkdir(parents=True, exist_ok=True)
        cs_p = meta_dir / f"{slug}_col_sockets.json"
        cs_p.write_text(json.dumps({"bundle": g["bundle"], "collision_mesh": f"{slug}_COL", "sockets": rec["sockets"]}, indent=2) + "\n", encoding="utf-8")
        ico_svg = ART_M6 / "icons" / "structures" / f"{slug}.svg"
        ico256 = ART_M6 / "icons" / "structures" / f"{slug}_256.png"
        ico64 = ART_M6 / "icons" / "structures" / f"{slug}_64.png"
        ico32 = ART_M6 / "icons" / "structures" / f"{slug}_32.png"
        generate_icon_bundle(ico_svg, ico256, ico64, ico32, slug, PALETTE["weathered_sage"], PALETTE["slate_concrete"], "bar")
        prev_p = meta_dir / f"{slug}_preview.json"
        prev_p.write_text(json.dumps({"bundle": g["bundle"], "valid_outline": "solid_diamond_cyan", "invalid_outline": "dashed_crossbar_red", "non_color_cue": True}, indent=2) + "\n", encoding="utf-8")
        dmg_p = meta_dir / f"{slug}_damage_repair.json"
        dmg_p.write_text(json.dumps({"bundle": g["bundle"], "states": ["intact", "damaged_50pct", "critical_15pct", "repaired"], "vfx_hook": "vfx.repair"}, indent=2) + "\n", encoding="utf-8")

        slot_bindings.extend([
            {"slot_id": f"{g['bundle']}.deliverable.01", "path": rec["blend"]},
            {"slot_id": f"{g['bundle']}.deliverable.02", "path": rec["glb"]},
            {"slot_id": f"{g['bundle']}.deliverable.03", "path": str(cs_p.relative_to(ROOT))},
            {"slot_id": f"{g['bundle']}.deliverable.04", "path": str(ico64.relative_to(ROOT))},
            {"slot_id": f"{g['bundle']}.deliverable.05", "path": str(prev_p.relative_to(ROOT))},
            {"slot_id": f"{g['bundle']}.deliverable.06", "path": str(dmg_p.relative_to(ROOT))},
            {"slot_id": f"{g['bundle']}.deliverable.07", "path": cap_structures["path"]},
        ])

    # 5. Biome, Deposits, POIs, Equipment, Character (12 bundles, 60 slots: .01..05)
    world_kinds = {"biome_bundle", "deposit_bundle", "poi_bundle", "equipment_bundle", "character_bundle"}
    for g in [x for x in art_groups if x["kind"] in world_kinds]:
        slug = g["target"].replace(".", "_")
        cat = "hero_machine" if g["kind"] in ("character_bundle", "poi_bundle") else "modular_structure"
        rec = export_blend_and_glb(slug, ART_M6 / "sources" / "world" / f"{slug}.blend", ART_M6 / "exports" / "world" / f"{slug}.glb", cat)
        glb_assets.append(rec)

        meta_dir = ART_M6 / "metadata" / "world"
        meta_dir.mkdir(parents=True, exist_ok=True)
        lcr_p = meta_dir / f"{slug}_lod_col_rig.json"
        lcr = {"bundle": g["bundle"], "lod0_tris": rec["lod0_tris"], "lod1_tris": rec["lod1_tris"], "lod2_tris": rec["lod2_tris"], "collision_mesh": f"{slug}_COL", "sockets": rec["sockets"]}
        if g["kind"] == "character_bundle":
            lcr["height_m"] = 1.75
            lcr["m6_active_clips"] = ["idle", "walk", "run", "sprint", "jump", "fall", "land", "interact", "gather", "repair", "carry", "use_tool", "equip", "hurt", "death", "respawn"]
            lcr["appearance_variants_zero_advantage"] = ["appearance.frontier_a", "appearance.frontier_b", "appearance.frontier_c"]
        lcr_p.write_text(json.dumps(lcr, indent=2) + "\n", encoding="utf-8")
        hk_p = meta_dir / f"{slug}_hooks.json"
        hk_p.write_text(json.dumps({"bundle": g["bundle"], "audio_hook": "audio.gather" if "deposit" in slug else "audio.forest", "vfx_hook": "vfx.resource_hit" if "deposit" in slug else "vfx.placement"}, indent=2) + "\n", encoding="utf-8")

        slot_bindings.extend([
            {"slot_id": f"{g['bundle']}.deliverable.01", "path": rec["blend"]},
            {"slot_id": f"{g['bundle']}.deliverable.02", "path": rec["glb"]},
            {"slot_id": f"{g['bundle']}.deliverable.03", "path": str(lcr_p.relative_to(ROOT))},
            {"slot_id": f"{g['bundle']}.deliverable.04", "path": str(hk_p.relative_to(ROOT))},
            {"slot_id": f"{g['bundle']}.deliverable.05", "path": cap_world["path"]},
        ])

    # 6. VFX Bundles (8 bundles, 32 slots: .01..04) + 1280x720 contact sheet
    vfx_colors = {
        "vfx.placement": PALETTE["amber_accent"],
        "vfx.resource_hit": PALETTE["copper_ore"],
        "vfx.smelter": PALETTE["active_glow"],
        "vfx.extractor": PALETTE["weathered_sage"],
        "vfx.assembler": PALETTE["slate_concrete"],
        "vfx.power": PALETTE["active_glow"],
        "vfx.conveyor": PALETTE["amber_accent"],
        "vfx.repair": PALETTE["weathered_sage"],
    }
    sheet = RgbaCanvas(1280, 720, (18, 24, 28, 255))
    for idx, g in enumerate([x for x in art_groups if x["kind"] == "vfx_bundle"]):
        slug = g["target"].replace(".", "_")
        col_hex = vfx_colors[g["target"]]
        src_p = ART_M6 / "vfx" / "sources" / f"{slug}.svg"
        rt_p = ART_M6 / "vfx" / "runtime" / f"{slug}_fx.json"
        fb_p = ART_M6 / "vfx" / "fallback" / f"{slug}_reduced_motion.json"
        for d in (src_p.parent, rt_p.parent, fb_p.parent):
            d.mkdir(parents=True, exist_ok=True)
        src_p.write_text(f'<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256"><rect width="256" height="256" fill="#12181C"/><circle cx="128" cy="128" r="72" fill="none" stroke="{col_hex}" stroke-width="10"/><polygon points="128,44 156,128 128,212 100,128" fill="{col_hex}"/></svg>\n', encoding="utf-8")
        rt_p.write_text(json.dumps({"bundle": g["bundle"], "target": g["target"], "max_particles": 32, "duration_ms": 650, "color_hex": col_hex, "non_color_silhouette": "diamond_burst"}, indent=2) + "\n", encoding="utf-8")
        fb_p.write_text(json.dumps({"bundle": g["bundle"], "target": g["target"], "reduced_motion": True, "flash_hz_max": 0.0, "static_high_contrast_badge": True, "color_hex": col_hex}, indent=2) + "\n", encoding="utf-8")
        cx = (idx % 4) * 310 + 35
        cy = (idx // 4) * 340 + 35
        rgba = hex_to_rgba(col_hex)
        sheet.fill_rect(cx, cy, cx + 280, cy + 300, (28, 37, 42, 255))
        sheet.stroke_rect(cx, cy, cx + 280, cy + 300, rgba, width=4)
        sheet.stroke_circle(cx + 140, cy + 125, 68, 8, rgba)
        sheet.fill_poly([(cx + 140, cy + 72), (cx + 178, cy + 125), (cx + 140, cy + 178), (cx + 102, cy + 125)], rgba)
        sheet.fill_rect(cx + 28, cy + 230, cx + 252, cy + 262, rgba)
        sheet.fill_rect(cx + 34, cy + 236, cx + 138, cy + 256, (18, 24, 28, 255))
        vfx_assets.append({"packet_id": g["id"], "bundle": g["bundle"], "source": str(src_p.relative_to(ROOT)), "runtime": str(rt_p.relative_to(ROOT)), "fallback": str(fb_p.relative_to(ROOT))})
        slot_bindings.extend([
            {"slot_id": f"{g['bundle']}.deliverable.01", "path": str(src_p.relative_to(ROOT))},
            {"slot_id": f"{g['bundle']}.deliverable.02", "path": str(rt_p.relative_to(ROOT))},
            {"slot_id": f"{g['bundle']}.deliverable.03", "path": str(fb_p.relative_to(ROOT))},
            {"slot_id": f"{g['bundle']}.deliverable.04", "path": "assets/M6/captures/m6_vfx_contact_sheet.png"},
        ])

    vfx_sheet_p = ART_M6 / "captures" / "m6_vfx_contact_sheet.png"
    sheet.save_png(vfx_sheet_p)
    cap_vfx = {"title": "M6 VFX & Reduced-Motion Contact Sheet", "path": str(vfx_sheet_p.relative_to(ROOT)), "sha256": sha256_file(vfx_sheet_p), "bytes": vfx_sheet_p.stat().st_size, "resolution": [1280, 720]}

    neg_glbs = export_negative_glbs()
    total_s = round(time.perf_counter() - t0, 3)

    manifest = {
        "schema_version": "1.0",
        "work_package": "WP-M6-ART",
        "milestone": "M6",
        "tool": f"Blender {bpy.app.version_string}",
        "treatment": "D-35 Treatment A (Abandoned industrial frontier)",
        "d33_budget_profile": "M5_REFERENCE_BUDGET_v1.0",
        "original_rights": "100% original procedural 3D meshes, icons, PBR textures, and VFX; $0 external spend; zero third-party assets",
        "external_spend_usd": 0,
        "total_bundles": len(art_groups),
        "total_deliverable_slots": len(slot_bindings),
        "total_wall_seconds": total_s,
        "glb_assets": glb_assets,
        "icon_assets": icon_assets,
        "vfx_assets": vfx_assets,
        "captures": [cap_machines, cap_structures, cap_world, cap_vfx],
        "negative_fixtures": neg_glbs,
        "deliverable_slot_bindings": slot_bindings,
    }
    m_path = ART_M6 / "m6-art-manifest.v1.0.json"
    m_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({
        "status": "GENERATED",
        "total_bundles": manifest["total_bundles"],
        "total_deliverable_slots": manifest["total_deliverable_slots"],
        "glb_assets": len(glb_assets),
        "total_wall_seconds": total_s,
        "manifest_sha256": sha256_file(m_path),
    }, indent=2))


if __name__ == "__main__":
    main()
