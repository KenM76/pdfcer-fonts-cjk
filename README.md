# pdfcer-fonts-cjk

Unmodified copies of four Noto Sans CJK fonts, kept here so that
[pdfcer](https://github.com/KenM76/pdfcer) can fetch a pinned CJK fallback
font without carrying 66 MB in its own repository.

pdfcer uses these only as an optional substitute when a PDF names a Chinese,
Japanese or Korean font it does not embed. They are not part of pdfcer's
regular download.

## Contents

| File | Language |
|---|---|
| `fonts/NotoSansCJKsc-Regular.otf` | Simplified Chinese |
| `fonts/NotoSansCJKtc-Regular.otf` | Traditional Chinese |
| `fonts/NotoSansCJKjp-Regular.otf` | Japanese |
| `fonts/NotoSansCJKkr-Regular.otf` | Korean |

`SHA256SUMS` lists the checksum of each file.

## Source

Copied byte for byte from <https://github.com/notofonts/noto-cjk>, directory
`Sans/OTF/`, at commit `f8d157532fbfaeda587e826d4cd5b21a49186f7c`. Nothing was
renamed, subset or otherwise modified. Each font's own name table carries its
copyright and trademark notices.

## Licence

The fonts are licensed under the SIL Open Font License, Version 1.1. The full
text, as distributed upstream, is in `OFL.txt`.

## Use from Rust

`Cargo.toml` and `src/lib.rs` expose each font as a static byte slice
(`pdfcer_fonts_cjk::JAPANESE` and so on) so a build can depend on this
repository by git revision. That file contains no logic.

pdfcer itself is MIT-licensed; that licence does not apply to these fonts.
