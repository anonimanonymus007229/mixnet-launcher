//! Change the visual language here, not in individual views.
pub mod color {
    pub const PAGE: u32 = 0x121311;
    pub const SURFACE: u32 = 0x191a17;
    pub const HOVER: u32 = 0x20211d;
    pub const PLATE: u32 = 0x292a25;
    pub const PLATE_HOVER: u32 = 0x34352d;
    pub const RULE: u32 = 0x34352f;
    pub const INK: u32 = 0xe8e6de;
    pub const SOFT: u32 = 0xc0beb3;
    pub const MUTED: u32 = 0x8e8f85;
    pub const ACCENT: u32 = 0xb69a68;
    pub const ACCENT_HOVER: u32 = 0xc5a978;
    pub const ACCENT_SELECTION: u32 = 0xb69a6848;
    pub const DANGER: u32 = 0xc97868;
    pub const DANGER_HOVER: u32 = 0xd38a7a;
    pub const DANGER_PLATE: u32 = 0x3b2b26;
    pub const SUCCESS: u32 = 0x85a17c;
}
pub mod layout {
    pub const SIDEBAR: f32 = 204.;
    pub const GUTTER: f32 = 36.;
    pub const ROW: f32 = 68.;
    pub const BUTTON: f32 = 38.;
    pub const RADIUS: f32 = 5.;
}
pub const FONT: &str = "Geist";
pub const MONO: &str = "Geist Mono";
