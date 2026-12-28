#!/usr/bin/env python3
"""Deterministic PNG capture renderer and cross-OS canonical RGB pixel hasher for M6-013."""
import hashlib
import json
import os
import sys
from PIL import Image, ImageDraw, ImageFont


def canonical_rgb_pixel_sha256(img_or_path):
    img = Image.open(img_or_path).convert("RGB") if isinstance(img_or_path, (str, os.PathLike)) else img_or_path.convert("RGB")
    h = hashlib.sha256()
    h.update(f"wf-m6-013-rgb-v1:{img.width}x{img.height}:".encode("ascii"))
    h.update(img.tobytes())
    return h.hexdigest(), [img.width, img.height]


if len(sys.argv) >= 2 and sys.argv[1] == "--hash-pixels":
    out = {}
    for p in sys.argv[2:]:
        digest, dims = canonical_rgb_pixel_sha256(p)
        out[os.path.basename(p)] = {"pixel_sha256": digest, "dimensions": dims}
    print(json.dumps(out, sort_keys=True))
    sys.exit(0)

OUT_DIR = sys.argv[1]
os.makedirs(OUT_DIR, exist_ok=True)
data = json.load(sys.stdin)

BG = (22, 26, 33)
PANEL = (34, 41, 52)
BORDER = (110, 128, 150)
TEXT = (238, 242, 248)
MUTED = (176, 188, 204)
ACCENT = {
    "DIAMOND_EMPTY": (235, 195, 72),
    "OCTAGON_FULL": (235, 140, 58),
    "LIGHTNING_SLASH": (225, 78, 78),
    "CIRCLE_PAUSE": (150, 165, 185),
    "TRIANGLE_EXCLAMATION": (235, 65, 65),
    "SHIELD_X": (210, 90, 175),
}


def draw_shape(draw, shape, cx, cy, r, color):
    if shape == "DIAMOND_EMPTY":
        pts = [(cx, cy - r), (cx + r, cy), (cx, cy + r), (cx - r, cy)]
        draw.polygon(pts, outline=color, width=5)
    elif shape == "OCTAGON_FULL":
        k = int(r * 0.42)
        pts = [
            (cx - k, cy - r), (cx + k, cy - r),
            (cx + r, cy - k), (cx + r, cy + k),
            (cx + k, cy + r), (cx - k, cy + r),
            (cx - r, cy + k), (cx - r, cy - k),
        ]
        draw.polygon(pts, outline=color, width=5)
        draw.line([(cx - r // 2, cy), (cx + r // 2, cy)], fill=color, width=5)
    elif shape == "LIGHTNING_SLASH":
        pts = [(cx + 6, cy - r), (cx - 14, cy + 2), (cx + 2, cy + 2), (cx - 8, cy + r)]
        draw.line(pts, fill=color, width=5)
        draw.line([(cx - r, cy - r), (cx + r, cy + r)], fill=TEXT, width=4)
    elif shape == "CIRCLE_PAUSE":
        draw.ellipse([cx - r, cy - r, cx + r, cy + r], outline=color, width=5)
        draw.rectangle([cx - 14, cy - 18, cx - 5, cy + 18], fill=color)
        draw.rectangle([cx + 5, cy - 18, cx + 14, cy + 18], fill=color)
    elif shape == "TRIANGLE_EXCLAMATION":
        pts = [(cx, cy - r), (cx + r, cy + r - 4), (cx - r, cy + r - 4)]
        draw.polygon(pts, outline=color, width=5)
        draw.line([(cx, cy - 16), (cx, cy + 10)], fill=color, width=5)
        draw.ellipse([cx - 4, cy + 16, cx + 4, cy + 24], fill=color)
    else:  # SHIELD_X
        pts = [(cx, cy - r), (cx + r - 4, cy - r // 2), (cx + r - 8, cy + r // 3), (cx, cy + r), (cx - r + 8, cy + r // 3), (cx - r + 4, cy - r // 2)]
        draw.polygon(pts, outline=color, width=5)
        draw.line([(cx - 14, cy - 14), (cx + 14, cy + 14)], fill=color, width=5)
        draw.line([(cx + 14, cy - 14), (cx - 14, cy + 14)], fill=color, width=5)


font = ImageFont.load_default()
written = []
pixel_hashes = {}
for cap in data["six_captures"]:
    img = Image.new("RGB", (960, 540), BG)
    draw = ImageDraw.Draw(img)
    draw.rectangle([24, 24, 936, 516], fill=PANEL, outline=BORDER, width=3)
    draw.rectangle([24, 24, 936, 84], fill=(42, 52, 66), outline=BORDER, width=2)
    draw.text((44, 46), f"WILD FUSION M6-013 DIAGNOSTICS | {cap['capture_id']} | {cap['scenario'].upper()}", fill=TEXT, font=font)
    draw.text((700, 46), f"REV #{cap['server_confirmed_revision']}  {cap['connection_badge']}", fill=MUTED, font=font)

    color = ACCENT.get(cap["non_color_shape"], (230, 180, 80))
    draw.rectangle([48, 112, 188, 252], fill=BG, outline=color, width=3)
    draw_shape(draw, cap["non_color_shape"], 118, 182, 42, color)

    draw.text((216, 120), f"BADGE: {cap['non_color_badge']}   SHAPE: {cap['non_color_shape']}", fill=color, font=font)
    draw.text((216, 152), f"MACHINE STATUS (SERVER-CONFIRMED): {cap['machine_status']}", fill=TEXT, font=font)
    draw.text((216, 184), f"EXPLANATION: {cap['explanation_text']}", fill=TEXT, font=font)
    draw.text((216, 216), f"RECOVERY HINT: {cap['recovery_hint']}", fill=(150, 230, 170), font=font)

    draw.rectangle([48, 280, 912, 404], fill=BG, outline=BORDER, width=2)
    draw.text((68, 298), f"LEDGER-MATCHED CAPACITY  |  INPUT: {cap['visible_input_ratio']}  |  OUTPUT: {cap['visible_output_ratio']}  |  POWER: {cap['visible_power_ratio']}", fill=TEXT, font=font)
    draw.text((68, 330), f"ACTIVE FAULT CODES: {', '.join(cap['active_fault_codes']) or 'NONE'}", fill=MUTED, font=font)
    draw.text((68, 362), f"VERIFIED RECOVERY TARGET: {cap['recovered_to_status']}", fill=(150, 230, 170), font=font)

    draw.text((48, 440), f"IF-08 READ-ONLY PROJECTION SHA256: {cap['bundle_sha256']}", fill=MUTED, font=font)
    draw.text((48, 472), "REDUNDANT NON-COLOR ICON + TEXT + RECOVERY ACTION (NO OPTIMISTIC CLIENT COMMIT)", fill=MUTED, font=font)

    out_path = os.path.join(OUT_DIR, cap["filename"])
    img.save(out_path, format="PNG", optimize=False)
    digest, dims = canonical_rgb_pixel_sha256(img)
    pixel_hashes[cap["filename"]] = {"pixel_sha256": digest, "dimensions": dims}
    written.append(out_path)

print(json.dumps({"rendered": len(written), "files": [os.path.basename(p) for p in written], "pixel_hashes": pixel_hashes}, sort_keys=True))
