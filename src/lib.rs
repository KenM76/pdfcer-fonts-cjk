//! Unmodified Noto Sans CJK Regular fonts (SIL Open Font License 1.1, see
//! `OFL.txt`) as static byte slices. No code beyond these constants.
#![no_std]

/// Noto Sans CJK SC Regular (Simplified Chinese), OpenType/CFF.
pub const SIMPLIFIED_CHINESE: &[u8] = include_bytes!("../fonts/NotoSansCJKsc-Regular.otf");
/// Noto Sans CJK TC Regular (Traditional Chinese), OpenType/CFF.
pub const TRADITIONAL_CHINESE: &[u8] = include_bytes!("../fonts/NotoSansCJKtc-Regular.otf");
/// Noto Sans CJK JP Regular (Japanese), OpenType/CFF.
pub const JAPANESE: &[u8] = include_bytes!("../fonts/NotoSansCJKjp-Regular.otf");
/// Noto Sans CJK KR Regular (Korean), OpenType/CFF.
pub const KOREAN: &[u8] = include_bytes!("../fonts/NotoSansCJKkr-Regular.otf");
