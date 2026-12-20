# Thermal receipt artwork

`hsi-logo-thermal.gray` is a 384 × 384, 8-bit grayscale raster with only black
and white pixels. It is derived from `frontend/public/hsi-logo.png` (SHA-256
`48298e8c9ac3dc1bdefb076345ed21efb719641942563937e0d7a722ff24b2da`).
The original transparent bounds are cropped, composited onto white, resized
and thresholded for thermal printing. The website artwork remains unchanged.

Run `python backend/assets/receipt/derive_logo.py` from the repository root
with Pillow installed to regenerate it after an approved logo update. The
backend embeds the checked-in raster at compile time and needs no Python or
network access at runtime. Newly generated PDFs use the current bundled logo
for both new and historical receipts.

Geist Bold is bundled under the existing license in
`backend/assets/fonts/Geist-LICENSE.txt`.
