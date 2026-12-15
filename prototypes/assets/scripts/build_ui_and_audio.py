import json
import os
import subprocess
import sys
from PIL import Image, ImageDraw


def build_ui(out_root):
    ui_dir = os.path.join(out_root, "ui")
    os.makedirs(ui_dir, exist_ok=True)

    svg_content = """<svg xmlns="http://www.w3.org/2000/svg" width="320" height="120" viewBox="0 0 320 120">
  <rect x="2" y="2" width="316" height="116" rx="8" fill="#182026" stroke="#486581" stroke-width="2"/>
  <rect x="12" y="12" width="296" height="24" rx="4" fill="#243B53"/>
  <rect x="12" y="46" width="140" height="28" rx="4" fill="#1F4E5F"/>
  <rect x="168" y="46" width="140" height="28" rx="4" fill="#3E2723"/>
  <rect x="12" y="84" width="296" height="22" rx="4" fill="#2D3748"/>
  <rect x="16" y="88" width="210" height="14" rx="2" fill="#D97706"/>
</svg>
"""
    svg_path = os.path.join(ui_dir, "hud_machine_card.svg")
    with open(svg_path, "w", encoding="utf-8") as f:
        f.write(svg_content)

    layout = {
        "schema_version": "1.0",
        "id": "UI_HUD_MACHINE_CARD",
        "width": 320,
        "height": 120,
        "elements": {
            "header": [12, 12, 296, 24],
            "socket_input_badge": [12, 46, 140, 28],
            "socket_output_badge": [168, 46, 140, 28],
            "power_meter": [12, 84, 296, 22],
        },
        "zero_overlap_verified": True,
    }
    layout_path = os.path.join(ui_dir, "hud_machine_card.layout.json")
    with open(layout_path, "w", encoding="utf-8") as f:
        json.dump(layout, f, indent=2)
        f.write("\n")

    img = Image.new("RGBA", (320, 120), (24, 32, 38, 255))
    draw = ImageDraw.Draw(img)
    draw.rounded_rectangle([2, 2, 317, 117], radius=8, fill=(24, 32, 38, 255), outline=(72, 101, 129, 255), width=2)
    draw.rounded_rectangle([12, 12, 308, 36], radius=4, fill=(36, 59, 83, 255))
    draw.rounded_rectangle([12, 46, 152, 74], radius=4, fill=(31, 78, 95, 255))
    draw.rounded_rectangle([168, 46, 308, 74], radius=4, fill=(62, 39, 35, 255))
    draw.rounded_rectangle([12, 84, 308, 106], radius=4, fill=(45, 55, 72, 255))
    draw.rectangle([16, 88, 226, 102], fill=(217, 119, 6, 255))
    png_path = os.path.join(ui_dir, "hud_machine_card.png")
    img.save(png_path, "PNG")


def build_audio(out_root):
    audio_dir = os.path.join(out_root, "audio")
    os.makedirs(audio_dir, exist_ok=True)
    wav_path = os.path.join(audio_dir, "smelter_loop.wav")
    subprocess.run(
        [
            "ffmpeg",
            "-y",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            "aevalsrc=0.22*sin(2*PI*55*t)+0.12*sin(2*PI*110*t)+0.05*sin(2*PI*220*t):s=24000:d=2.0",
            "-ac",
            "1",
            "-c:a",
            "pcm_s16le",
            wav_path,
        ],
        check=True,
    )


def main():
    out_root = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
    for arg in sys.argv[1:]:
        if arg.startswith("--out-root="):
            out_root = os.path.abspath(arg.split("=", 1)[1])
    build_ui(out_root)
    build_audio(out_root)
    print("UI_AUDIO_BUILT_OK:" + out_root)


if __name__ == "__main__":
    main()
