"""Regenerate the thermal logo from the website original (requires Pillow)."""
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
original = Image.open(HERE.parents[2] / 'frontend/public/hsi-logo.png').convert('RGBA')
original = original.crop(original.getchannel('A').getbbox())
white = Image.new('RGBA', original.size, 'white')
white.alpha_composite(original)
gray = white.convert('L').resize((384, 384), Image.Resampling.LANCZOS)
gray = gray.point(lambda value: 0 if value < 185 else 255, mode='L')
(HERE / 'hsi-logo-thermal.gray').write_bytes(gray.tobytes())
gray.save(HERE.parents[2] / 'frontend/src/features/receipts/receipt-logo.png', optimize=True)
