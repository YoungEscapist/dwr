//! Port of config.def.h.  As with dwl, configuration is done by editing this
//! file and recompiling.

use crate::dwl::{monocle, tile};
use crate::ffi::*;
use crate::state::{AxisDir, CursorMode, Monitor};

pub const fn color(hex: u32) -> [f32; 4] {
    [
        ((hex >> 24) & 0xff) as f32 / 255.0,
        ((hex >> 16) & 0xff) as f32 / 255.0,
        ((hex >> 8) & 0xff) as f32 / 255.0,
        (hex & 0xff) as f32 / 255.0,
    ]
}

/* appearance */
pub const SLOPPYFOCUS: bool = true; // focus follows mouse
/// true means idle inhibitors will disable idle tracking even if their surface isn't visible
pub const BYPASS_SURFACE_VISIBILITY: bool = false;
pub const BORDERPX: i32 = 1; // border pixel of windows
pub const SNAP: i32 = 32; // snap pixel
pub const ROOTCOLOR: [f32; 4] = color(0x222222ff);
pub const BORDERCOLOR: [f32; 4] = color(0x444444ff);
pub const FOCUSCOLOR: [f32; 4] = color(0x005577ff);
pub const URGENTCOLOR: [f32; 4] = color(0xff0000ff);
/// This conforms to the xdg-protocol. Set the alpha to zero to restore the old behavior
pub const FULLSCREEN_BG: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

/* tagging - TAGCOUNT must be no greater than 31 */
pub const TAGCOUNT: u32 = 9;

/* logging */
pub const LOG_LEVEL: wlr_log_importance = WLR_ERROR;

pub struct Rule {
    pub id: Option<&'static str>,
    pub title: Option<&'static str>,
    pub tags: u32,
    pub isfloating: bool,
    pub monitor: i32,
}

pub const RULES: &[Rule] = &[
    /* app_id, title, tags mask, isfloating, monitor */
    // Start on currently visible tags floating, not tiled
    Rule { id: Some("Gimp_EXAMPLE"), title: None, tags: 0, isfloating: true, monitor: -1 },
    // Start on ONLY tag "9"
    Rule { id: Some("firefox_EXAMPLE"), title: None, tags: 1 << 8, isfloating: false, monitor: -1 },
];

pub struct Layout {
    pub symbol: &'static str,
    /// No arrange function means floating behavior.
    pub arrange: Option<unsafe fn(*mut Monitor)>,
}

pub const LAYOUTS: &[Layout] = &[
    Layout { symbol: "[]=", arrange: Some(tile) },
    Layout { symbol: "><>", arrange: None },
    Layout { symbol: "[M]", arrange: Some(monocle) },
];

pub struct MonitorRule {
    pub name: Option<&'static str>,
    pub mfact: f32,
    pub nmaster: i32,
    pub scale: f32,
    pub lt: usize, // index into LAYOUTS
    pub rr: wl_output_transform,
    pub x: i32,
    pub y: i32,
}

/// (x=-1, y=-1) is reserved as an "autoconfigure" monitor position indicator.
/// WARNING: negative values other than (-1, -1) cause problems with Xwayland
/// clients due to https://gitlab.freedesktop.org/xorg/xserver/-/issues/899
/// The last rule (name None) is the default and must stay.
pub const MONRULES: &[MonitorRule] = &[
    // example of a HiDPI laptop monitor:
    // MonitorRule { name: Some("eDP-1"), mfact: 0.5, nmaster: 1, scale: 2.0, lt: 0,
    //               rr: WL_OUTPUT_TRANSFORM_NORMAL, x: -1, y: -1 },
    MonitorRule {
        name: None,
        mfact: 0.55,
        nmaster: 1,
        scale: 1.0,
        lt: 0,
        rr: WL_OUTPUT_TRANSFORM_NORMAL,
        x: -1,
        y: -1,
    },
];

/* keyboard */
pub struct XkbRules {
    pub rules: Option<&'static str>,
    pub model: Option<&'static str>,
    pub layout: Option<&'static str>,
    pub variant: Option<&'static str>,
    pub options: Option<&'static str>,
}

/// e.g. `options: Some("ctrl:nocaps")`
pub const XKB_RULES: XkbRules = XkbRules {
    rules: None,
    model: None,
    layout: None,
    variant: None,
    options: None,
};

pub const REPEAT_RATE: i32 = 25;
pub const REPEAT_DELAY: i32 = 600;

/* Trackpad */
pub const TAP_TO_CLICK: bool = true;
pub const TAP_AND_DRAG: bool = true;
pub const DRAG_LOCK: bool = true;
pub const NATURAL_SCROLLING: bool = false;
pub const DISABLE_WHILE_TYPING: bool = true;
pub const LEFT_HANDED: bool = false;
pub const MIDDLE_BUTTON_EMULATION: bool = false;
/// LIBINPUT_CONFIG_SCROLL_{NO_SCROLL,2FG,EDGE,ON_BUTTON_DOWN}
pub const SCROLL_METHOD: libinput_config_scroll_method = LIBINPUT_CONFIG_SCROLL_2FG;
/// LIBINPUT_CONFIG_CLICK_METHOD_{NONE,BUTTON_AREAS,CLICKFINGER}
pub const CLICK_METHOD: libinput_config_click_method = LIBINPUT_CONFIG_CLICK_METHOD_BUTTON_AREAS;
/// LIBINPUT_CONFIG_SEND_EVENTS_{ENABLED,DISABLED,DISABLED_ON_EXTERNAL_MOUSE}
pub const SEND_EVENTS_MODE: u32 = LIBINPUT_CONFIG_SEND_EVENTS_ENABLED;
/// LIBINPUT_CONFIG_ACCEL_PROFILE_{FLAT,ADAPTIVE}
pub const ACCEL_PROFILE: libinput_config_accel_profile = LIBINPUT_CONFIG_ACCEL_PROFILE_ADAPTIVE;
pub const ACCEL_SPEED: f64 = 0.0;
/// LIBINPUT_CONFIG_TAP_MAP_LRM -- 1/2/3 finger tap maps to left/right/middle
/// LIBINPUT_CONFIG_TAP_MAP_LMR -- 1/2/3 finger tap maps to left/middle/right
pub const BUTTON_MAP: libinput_config_tap_button_map = LIBINPUT_CONFIG_TAP_MAP_LRM;

/// Everything a key, button or axis binding can do (dwl's function + Arg).
#[derive(Copy, Clone, Debug)]
pub enum Action {
    Spawn(&'static [&'static str]),
    FocusStack(i32),
    IncNMaster(i32),
    /// < 1.0 adds to mfact, > 1.0 sets it to `value - 1.0`
    SetMFact(f32),
    Zoom,
    View(u32),
    ToggleView(u32),
    Tag(u32),
    ToggleTag(u32),
    KillClient,
    /// None toggles between the two most recent layouts
    SetLayout(Option<usize>),
    ToggleFloating,
    ToggleFullscreen,
    FocusMon(wlr_direction),
    TagMon(wlr_direction),
    MoveResize(CursorMode),
    Chvt(u32),
    Quit,
}

pub struct Key {
    pub modifiers: u32,
    pub keysym: xkb_keysym_t,
    pub action: Action,
}

pub struct Button {
    pub modifiers: u32,
    pub button: u32,
    pub action: Action,
}

pub struct Axis {
    pub modifiers: u32,
    pub dir: AxisDir,
    pub action: Action,
}

/// If you want to use the windows key for MODKEY, use WLR_MODIFIER_LOGO
pub const MODKEY: u32 = WLR_MODIFIER_ALT;
const SHIFT: u32 = WLR_MODIFIER_SHIFT;
const CTRL: u32 = WLR_MODIFIER_CTRL;
const ALT: u32 = WLR_MODIFIER_ALT;

/* commands */
pub const TERMCMD: &[&str] = &["foot"];
pub const MENUCMD: &[&str] = &["wmenu-run"];

/// Helper for spawning shell commands in the pre dwm-5.0 fashion.
#[macro_export]
macro_rules! shcmd {
    ($cmd:expr) => {
        $crate::config::Action::Spawn(&["/bin/sh", "-c", $cmd])
    };
}

pub fn keys() -> Vec<Key> {
    use Action::*;
    let k = |modifiers, keysym, action| Key { modifiers, keysym, action };
    let mut keys = vec![
        k(MODKEY, XKB_KEY_p, Spawn(MENUCMD)),
        k(MODKEY | SHIFT, XKB_KEY_Return, Spawn(TERMCMD)),
        k(MODKEY, XKB_KEY_j, FocusStack(1)),
        k(MODKEY, XKB_KEY_k, FocusStack(-1)),
        k(MODKEY, XKB_KEY_i, IncNMaster(1)),
        k(MODKEY, XKB_KEY_d, IncNMaster(-1)),
        k(MODKEY, XKB_KEY_h, SetMFact(-0.05)),
        k(MODKEY, XKB_KEY_l, SetMFact(0.05)),
        k(MODKEY, XKB_KEY_Return, Zoom),
        k(MODKEY, XKB_KEY_Tab, View(0)),
        k(MODKEY | SHIFT, XKB_KEY_c, KillClient),
        k(MODKEY, XKB_KEY_t, SetLayout(Some(0))),
        k(MODKEY, XKB_KEY_f, SetLayout(Some(1))),
        k(MODKEY, XKB_KEY_m, SetLayout(Some(2))),
        k(MODKEY, XKB_KEY_space, SetLayout(None)),
        k(MODKEY | SHIFT, XKB_KEY_space, ToggleFloating),
        k(MODKEY, XKB_KEY_e, ToggleFullscreen),
        k(MODKEY, XKB_KEY_0, View(!0)),
        k(MODKEY | SHIFT, XKB_KEY_0, Tag(!0)),
        k(MODKEY, XKB_KEY_comma, FocusMon(WLR_DIRECTION_LEFT)),
        k(MODKEY, XKB_KEY_period, FocusMon(WLR_DIRECTION_RIGHT)),
        k(MODKEY | SHIFT, XKB_KEY_comma, TagMon(WLR_DIRECTION_LEFT)),
        k(MODKEY | SHIFT, XKB_KEY_period, TagMon(WLR_DIRECTION_RIGHT)),
        k(MODKEY | SHIFT, XKB_KEY_q, Quit),
        // Ctrl-Alt-Backspace and Ctrl-Alt-Fx used to be handled by X server
        k(CTRL | ALT, XKB_KEY_BackSpace, Quit),
    ];
    // TAGKEYS
    for tag in 0..TAGCOUNT {
        let key = XKB_KEY_1 + tag;
        keys.push(k(MODKEY, key, View(1 << tag)));
        keys.push(k(MODKEY | CTRL, key, ToggleView(1 << tag)));
        keys.push(k(MODKEY | SHIFT, key, Tag(1 << tag)));
        keys.push(k(MODKEY | CTRL | SHIFT, key, ToggleTag(1 << tag)));
    }
    // Ctrl-Alt-Fx is used to switch to another VT, if you don't know what a VT
    // is do not remove them.
    for n in 1..=12 {
        keys.push(k(CTRL | ALT, XKB_KEY_F1 + n - 1, Chvt(n)));
    }
    keys
}

pub const BUTTONS: &[Button] = &[
    Button { modifiers: MODKEY, button: BTN_LEFT, action: Action::MoveResize(CursorMode::Move) },
    Button { modifiers: MODKEY, button: BTN_MIDDLE, action: Action::ToggleFloating },
    Button { modifiers: MODKEY, button: BTN_RIGHT, action: Action::MoveResize(CursorMode::Resize) },
];

pub const AXES: &[Axis] = &[
    Axis { modifiers: MODKEY, dir: AxisDir::Up, action: shcmd!("volume-up_EXAMPLE") },
    Axis { modifiers: MODKEY, dir: AxisDir::Down, action: shcmd!("volume-down_EXAMPLE") },
];
