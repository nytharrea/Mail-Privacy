//! Canonical cross-platform vector icon specification catalog ("Nythe Line").
//!
//! All 51 core icons, extended utility icons, and selected navigation variants
//! live here on a normalized 24x24 viewport grid so Android, Desktop, and future
//! frontends share one verified geometric source of truth.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IconVectorSpec {
    pub key: String,
    pub stroke_paths: Vec<String>,
    pub fill_paths: Vec<String>,
    pub stroke_width: f32,
    pub auto_mirror: bool,
    pub is_core_51: bool,
}

struct StaticIconDef {
    key: &'static str,
    stroke_paths: &'static [&'static str],
    fill_paths: &'static [&'static str],
    stroke_width: f32,
    auto_mirror: bool,
    is_core_51: bool,
}

const OVERVIEW_PATH: &str = "M5.7,3.5 H8.5 A2.2,2.2 0 0 1 10.7,5.7 V10.6 A2.2,2.2 0 0 1 8.5,12.8 H5.7 A2.2,2.2 0 0 1 3.5,10.6 V5.7 A2.2,2.2 0 0 1 5.7,3.5 Z M15.5,3.5 H18.3 A2.2,2.2 0 0 1 20.5,5.7 V6.6 A2.2,2.2 0 0 1 18.3,8.8 H15.5 A2.2,2.2 0 0 1 13.3,6.6 V5.7 A2.2,2.2 0 0 1 15.5,3.5 Z M15.5,11.7 H18.3 A2.2,2.2 0 0 1 20.5,13.9 V18.3 A2.2,2.2 0 0 1 18.3,20.5 H15.5 A2.2,2.2 0 0 1 13.3,18.3 V13.9 A2.2,2.2 0 0 1 15.5,11.7 Z M5.7,15.7 H8.5 A2.2,2.2 0 0 1 10.7,17.9 V18.3 A2.2,2.2 0 0 1 8.5,20.5 H5.7 A2.2,2.2 0 0 1 3.5,18.3 V17.9 A2.2,2.2 0 0 1 5.7,15.7 Z";
const AT_SIGN_PATH: &str = "M8.2,12 A3.8,3.8 0 1 0 15.8,12 A3.8,3.8 0 1 0 8.2,12 Z M15.8,8.2 V13.2 A2.8,2.8 0 0 0 21.4,13.2 V12 A9.4,9.4 0 1 0 17.4,19.6";
const INBOX_PATH: &str = "M3,13 H8 L9.5,16 H14.5 L16,13 H21 M3,13 L5.4,5.8 A2,2 0 0 1 7.3,4.4 H16.7 A2,2 0 0 1 18.6,5.8 L21,13 V18 A2,2 0 0 1 19,20 H5 A2,2 0 0 1 3,18 Z";
const SLIDERS_PATH: &str = "M4,7 H9.5 M14.5,7 H20 M4,17 H6.5 M11.5,17 H20 M9.5,7 A2.5,2.5 0 1 0 14.5,7 A2.5,2.5 0 1 0 9.5,7 Z M6.5,17 A2.5,2.5 0 1 0 11.5,17 A2.5,2.5 0 1 0 6.5,17 Z";
const SETTINGS_PATH: &str = "M10.08,5.06 L10.77,2.68 L13.23,2.68 L13.92,5.06 L15.55,5.73 L17.72,4.54 L19.46,6.28 L18.27,8.45 L18.94,10.08 L21.32,10.77 L21.32,13.23 L18.94,13.92 L18.27,15.55 L19.46,17.72 L17.72,19.46 L15.55,18.27 L13.92,18.94 L13.23,21.32 L10.77,21.32 L10.08,18.94 L8.45,18.27 L6.28,19.46 L4.54,17.72 L5.73,15.55 L5.06,13.92 L2.68,13.23 L2.68,10.77 L5.06,10.08 L5.73,8.45 L4.54,6.28 L6.28,4.54 L8.45,5.73 Z M9.1,12 A2.9,2.9 0 1 0 14.9,12 A2.9,2.9 0 1 0 9.1,12 Z";

const ICON_CATALOG: &[StaticIconDef] = &[
    StaticIconDef {
        key: "NytheMark",
        stroke_paths: &[
            "M4.5,6.2 H19.5 A1.5,1.5 0 0 1 21,7.7 V16.3 A1.5,1.5 0 0 1 19.5,17.8 H4.5 A1.5,1.5 0 0 1 3,16.3 V7.7 A1.5,1.5 0 0 1 4.5,6.2 Z",
            "M3.6,7.4 L12,13.4 L20.4,7.4",
            "M16.8,3.2 L7.2,20.8",
        ],
        fill_paths: &[],
        stroke_width: 1.85,
        auto_mirror: false,
        is_core_51: false,
    },
    StaticIconDef {
        key: "Add",
        stroke_paths: &["M12,5 V19 M5,12 H19"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Alert",
        stroke_paths: &["M12,3.9 L21,19.3 A1.3,1.3 0 0 1 19.9,21.2 H4.1 A1.3,1.3 0 0 1 3,19.3 L12,3.9 Z M12,10 V14.4"],
        fill_paths: &["M10.9,17.5 A1.1,1.1 0 1 0 13.1,17.5 A1.1,1.1 0 1 0 10.9,17.5 Z"],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "ArrowDown",
        stroke_paths: &["M12,5 V19 M5.5,12.5 L12,19 L18.5,12.5"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: false,
    },
    StaticIconDef {
        key: "ArrowLeft",
        stroke_paths: &["M19,12 H5 M11,6 L5,12 L11,18"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: true,
        is_core_51: true,
    },
    StaticIconDef {
        key: "ArrowUp",
        stroke_paths: &["M12,19 V5 M5.5,11.5 L12,5 L18.5,11.5"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: false,
    },
    StaticIconDef {
        key: "AtSign",
        stroke_paths: &[AT_SIGN_PATH],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Ban",
        stroke_paths: &["M3,12 A9,9 0 1 0 21,12 A9,9 0 1 0 3,12 Z M5.6,5.6 L18.4,18.4"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Bell",
        stroke_paths: &["M6,16.5 H18 L16.5,14 V10 A4.5,4.5 0 0 0 7.5,10 V14 Z M10,19.5 A2,2 0 0 0 14,19.5"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: false,
    },
    StaticIconDef {
        key: "Bug",
        stroke_paths: &["M8,9 H16 V15 A4,4 0 0 1 8,15 Z M9.5,9 V7.5 A2.5,2.5 0 0 1 14.5,7.5 V9 M4,11 H8 M16,11 H20 M5,16 L8,14.5 M19,16 L16,14.5 M5,7 L8,9 M19,7 L16,9"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: false,
    },
    StaticIconDef {
        key: "Check",
        stroke_paths: &["M5,12.5 L10,17.5 L19,7"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "CheckBox",
        stroke_paths: &["M5,5 H19 A2,2 0 0 1 21,7 V17 A2,2 0 0 1 19,19 H5 A2,2 0 0 1 3,17 V7 A2,2 0 0 1 5,5 Z M8,12 L11,15 L16.5,9"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: false,
    },
    StaticIconDef {
        key: "CheckCircle",
        stroke_paths: &["M3,12 A9,9 0 1 0 21,12 A9,9 0 1 0 3,12 Z M8,12.3 L11,15.3 L16.3,9.3"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "ChevronDown",
        stroke_paths: &["M5,9 L12,16 L19,9"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "ChevronRight",
        stroke_paths: &["M9,5 L16,12 L9,19"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: true,
        is_core_51: true,
    },
    StaticIconDef {
        key: "ChevronUp",
        stroke_paths: &["M6,15 L12,9 L18,15"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: false,
    },
    StaticIconDef {
        key: "Clock",
        stroke_paths: &["M3,12 A9,9 0 1 0 21,12 A9,9 0 1 0 3,12 Z M12,7 V12 L15.6,14.2"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Close",
        stroke_paths: &["M6,6 L18,18 M18,6 L6,18"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Contrast",
        stroke_paths: &["M3.5,12 A8.5,8.5 0 1 0 20.5,12 A8.5,8.5 0 1 0 3.5,12 Z M12,3.5 V20.5"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: false,
    },
    StaticIconDef {
        key: "Copy",
        stroke_paths: &["M11,8.5 H17 A2.5,2.5 0 0 1 19.5,11 V17 A2.5,2.5 0 0 1 17,19.5 H11 A2.5,2.5 0 0 1 8.5,17 V11 A2.5,2.5 0 0 1 11,8.5 Z M15.5,8.5 V6.5 A2.5,2.5 0 0 0 13,4 H6.5 A2.5,2.5 0 0 0 4,6.5 V13 A2.5,2.5 0 0 0 6.5,15.5 H8.5"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Device",
        stroke_paths: &["M9.6,2.6 H14.4 A2.8,2.8 0 0 1 17.2,5.4 V18.6 A2.8,2.8 0 0 1 14.4,21.4 H9.6 A2.8,2.8 0 0 1 6.8,18.6 V5.4 A2.8,2.8 0 0 1 9.6,2.6 Z M9.6,11.6 L11.6,13.6 L14.6,10 M10.8,18.2 H13.2"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Dice",
        stroke_paths: &["M8.2,4 H15.8 A4.2,4.2 0 0 1 20,8.2 V15.8 A4.2,4.2 0 0 1 15.8,20 H8.2 A4.2,4.2 0 0 1 4,15.8 V8.2 A4.2,4.2 0 0 1 8.2,4 Z"],
        fill_paths: &["M7.25,8.6 A1.35,1.35 0 1 0 9.95,8.6 A1.35,1.35 0 1 0 7.25,8.6 Z M14.05,8.6 A1.35,1.35 0 1 0 16.75,8.6 A1.35,1.35 0 1 0 14.05,8.6 Z M10.65,12 A1.35,1.35 0 1 0 13.35,12 A1.35,1.35 0 1 0 10.65,12 Z M7.25,15.4 A1.35,1.35 0 1 0 9.95,15.4 A1.35,1.35 0 1 0 7.25,15.4 Z M14.05,15.4 A1.35,1.35 0 1 0 16.75,15.4 A1.35,1.35 0 1 0 14.05,15.4 Z"],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "DoneAll",
        stroke_paths: &["M3.5,12.5 L7.5,16.5 L15.5,8 M10.5,16.5 L12.5,16.5 L20.5,8"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: false,
    },
    StaticIconDef {
        key: "Download",
        stroke_paths: &["M12,4 V15 M7,10.5 L12,15.5 L17,10.5 M5,20 H19"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Edit",
        stroke_paths: &["M4,20 L5,15.5 L16.3,4.2 A1.5,1.5 0 0 1 18.4,4.2 L19.8,5.6 A1.5,1.5 0 0 1 19.8,7.7 L8.5,19 Z M14.5,6 L18,9.5"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "External",
        stroke_paths: &["M14,4 H20 V10 M20,4 L11.5,12.5 M18,14.5 V18 A2,2 0 0 1 16,20 H6 A2,2 0 0 1 4,18 V8 A2,2 0 0 1 6,6 H9.5"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Eye",
        stroke_paths: &["M2.5,12 C5,7.6 8.4,5.6 12,5.6 C15.6,5.6 19,7.6 21.5,12 C19,16.4 15.6,18.4 12,18.4 C8.4,18.4 5,16.4 2.5,12 Z M9,12 A3,3 0 1 0 15,12 A3,3 0 1 0 9,12 Z"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "EyeOff",
        stroke_paths: &["M2.5,12 C5,7.6 8.4,5.6 12,5.6 C15.6,5.6 19,7.6 21.5,12 C19,16.4 15.6,18.4 12,18.4 C8.4,18.4 5,16.4 2.5,12 Z M9,12 A3,3 0 1 0 15,12 A3,3 0 1 0 9,12 Z M4,4 L20,20"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Filter",
        stroke_paths: &["M4,5.5 H20 L14,12.5 V18.5 L10,20 V12.5 Z"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "FilterOff",
        stroke_paths: &["M4,5.5 H20 L14,12.5 V18.5 L10,20 V12.5 Z M4,4 L20,20"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: false,
    },
    StaticIconDef {
        key: "Forward",
        stroke_paths: &["M3.5,12 H6.4 M11.6,12 H20 M15.4,7.4 L20,12 L15.4,16.6"],
        fill_paths: &["M6.9,12 A2.1,2.1 0 1 0 11.1,12 A2.1,2.1 0 1 0 6.9,12 Z"],
        stroke_width: 2.0,
        auto_mirror: true,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Globe",
        stroke_paths: &["M3,12 A9,9 0 1 0 21,12 A9,9 0 1 0 3,12 Z M3,12 H21 M12,3 C9.2,6 8,9 8,12 C8,15 9.2,18 12,21 M12,3 C14.8,6 16,9 16,12 C16,15 14.8,18 12,21"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Inbox",
        stroke_paths: &[INBOX_PATH],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Info",
        stroke_paths: &["M3,12 A9,9 0 1 0 21,12 A9,9 0 1 0 3,12 Z M12,11 V16.4"],
        fill_paths: &["M10.8,7.7 A1.2,1.2 0 1 0 13.2,7.7 A1.2,1.2 0 1 0 10.8,7.7 Z"],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Key",
        stroke_paths: &["M3.7,15.6 A3.9,3.9 0 1 0 11.5,15.6 A3.9,3.9 0 1 0 3.7,15.6 Z M10.5,12.8 L20,3.5 M16.4,7 L19,9.6"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Lock",
        stroke_paths: &["M7.6,10.5 H16.4 A2.6,2.6 0 0 1 19,13.1 V18.4 A2.6,2.6 0 0 1 16.4,21 H7.6 A2.6,2.6 0 0 1 5,18.4 V13.1 A2.6,2.6 0 0 1 7.6,10.5 Z M8,10.5 V8 A4,4 0 0 1 16,8 V10.5"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "LogOut",
        stroke_paths: &["M9,4 H6 A2,2 0 0 0 4,6 V18 A2,2 0 0 0 6,20 H9 M16,8 L20,12 L16,16 M20,12 H9"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: true,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Mail",
        stroke_paths: &["M6.2,5.5 H17.8 A3.2,3.2 0 0 1 21,8.7 V15.3 A3.2,3.2 0 0 1 17.8,18.5 H6.2 A3.2,3.2 0 0 1 3,15.3 V8.7 A3.2,3.2 0 0 1 6.2,5.5 Z M4,7.6 L12,13.4 L20,7.6"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Megaphone",
        stroke_paths: &["M4,10 V14 H7.5 L16.5,18.5 V5.5 L7.5,10 Z M19,9.5 A4,4 0 0 1 19,14.5 M7.5,14 L9,19"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: false,
    },
    StaticIconDef {
        key: "Moon",
        stroke_paths: &["M20,14.6 A8.5,8.5 0 1 1 9.4,4 A6.8,6.8 0 0 0 20,14.6 Z"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "More",
        stroke_paths: &[],
        fill_paths: &["M10.3,5.5 A1.7,1.7 0 1 0 13.7,5.5 A1.7,1.7 0 1 0 10.3,5.5 Z M10.3,12 A1.7,1.7 0 1 0 13.7,12 A1.7,1.7 0 1 0 10.3,12 Z M10.3,18.5 A1.7,1.7 0 1 0 13.7,18.5 A1.7,1.7 0 1 0 10.3,18.5 Z"],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "MotionOff",
        stroke_paths: &["M12,4 A8,8 0 1 0 20,12 M4,4 L20,20"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: false,
    },
    StaticIconDef {
        key: "Notes",
        stroke_paths: &["M5,7 H19 M5,12 H19 M5,17 H13"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: false,
    },
    StaticIconDef {
        key: "Overview",
        stroke_paths: &[OVERVIEW_PATH],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Palette",
        stroke_paths: &["M12,3.5 A8.5,8.5 0 1 0 12,20.5 H13.5 A2,2 0 0 0 15.5,18.5 A2,2 0 0 1 17.5,16.5 H18.5 A2,2 0 0 0 20.5,14.5 A8.5,8.5 0 0 0 12,3.5 Z"],
        fill_paths: &["M7.5,11 A1.1,1.1 0 1 0 9.7,11 A1.1,1.1 0 1 0 7.5,11 Z M10.5,7.5 A1.1,1.1 0 1 0 12.7,7.5 A1.1,1.1 0 1 0 10.5,7.5 Z M14.3,9 A1.1,1.1 0 1 0 16.5,9 A1.1,1.1 0 1 0 14.3,9 Z"],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: false,
    },
    StaticIconDef {
        key: "Paste",
        stroke_paths: &["M7.6,5.2 H16.4 A2.6,2.6 0 0 1 19,7.8 V18.4 A2.6,2.6 0 0 1 16.4,21 H7.6 A2.6,2.6 0 0 1 5,18.4 V7.8 A2.6,2.6 0 0 1 7.6,5.2 Z M10.4,3 H13.6 A1.6,1.6 0 0 1 15.2,4.6 V5.8 A1.6,1.6 0 0 1 13.6,7.4 H10.4 A1.6,1.6 0 0 1 8.8,5.8 V4.6 A1.6,1.6 0 0 1 10.4,3 Z"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Pause",
        stroke_paths: &["M7.9,5 H8.7 A1.4,1.4 0 0 1 10.1,6.4 V17.6 A1.4,1.4 0 0 1 8.7,19 H7.9 A1.4,1.4 0 0 1 6.5,17.6 V6.4 A1.4,1.4 0 0 1 7.9,5 Z M15.3,5 H16.1 A1.4,1.4 0 0 1 17.5,6.4 V17.6 A1.4,1.4 0 0 1 16.1,19 H15.3 A1.4,1.4 0 0 1 13.9,17.6 V6.4 A1.4,1.4 0 0 1 15.3,5 Z"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Pin",
        stroke_paths: &["M12,16.5 V21 M8.2,3.8 H15.8 L14.8,9.6 L18,13 V15.2 H6 V13 L9.2,9.6 Z"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Play",
        stroke_paths: &["M7.5,5 L19,12 L7.5,19 Z"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Pulse",
        stroke_paths: &["M3,12 H7 L10,5 L14,19 L17,12 H21"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Refresh",
        stroke_paths: &["M19.5,12 A7.5,7.5 0 1 1 16.9,6.3 M19.8,4 V8.6 H15.2"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Reply",
        stroke_paths: &["M9.5,6.5 L4,12 L9.5,17.5 M4,12 H13.5 A6.5,6.5 0 0 1 20,18.5 V19.5"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: true,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Scan",
        stroke_paths: &["M4,8.2 V6.2 A2.2,2.2 0 0 1 6.2,4 H8.2 M15.8,4 H17.8 A2.2,2.2 0 0 1 20,6.2 V8.2 M20,15.8 V17.8 A2.2,2.2 0 0 1 17.8,20 H15.8 M8.2,20 H6.2 A2.2,2.2 0 0 1 4,17.8 V15.8 M8.6,12 A3.4,3.4 0 1 0 15.4,12 A3.4,3.4 0 1 0 8.6,12 Z"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Science",
        stroke_paths: &["M9.5,3.5 H14.5 M10.5,3.5 V9 L5.5,18 A2,2 0 0 0 7.2,21 H16.8 A2,2 0 0 0 18.5,18 L13.5,9 V3.5 M7.8,15 H16.2"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: false,
    },
    StaticIconDef {
        key: "Search",
        stroke_paths: &["M4.5,11 A6.5,6.5 0 1 0 17.5,11 A6.5,6.5 0 1 0 4.5,11 Z M16,16 L20.5,20.5"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Send",
        stroke_paths: &["M20.5,3.5 L10.2,13.8 M20.5,3.5 L14.2,20.5 L10.2,13.8 L3.5,9.8 Z"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: true,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Server",
        stroke_paths: &["M6.2,4 H17.8 A2.2,2.2 0 0 1 20,6.2 V8 A2.2,2.2 0 0 1 17.8,10.2 H6.2 A2.2,2.2 0 0 1 4,8 V6.2 A2.2,2.2 0 0 1 6.2,4 Z M6.2,13.8 H17.8 A2.2,2.2 0 0 1 20,16 V17.8 A2.2,2.2 0 0 1 17.8,20 H6.2 A2.2,2.2 0 0 1 4,17.8 V16 A2.2,2.2 0 0 1 6.2,13.8 Z"],
        fill_paths: &["M7,7.1 A1,1 0 1 0 9,7.1 A1,1 0 1 0 7,7.1 Z M7,16.9 A1,1 0 1 0 9,16.9 A1,1 0 1 0 7,16.9 Z"],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Settings",
        stroke_paths: &[SETTINGS_PATH],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Shield",
        stroke_paths: &["M12,3 L19.5,6 V11.5 C19.5,16 16.5,19.4 12,21 C7.5,19.4 4.5,16 4.5,11.5 V6 Z"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "ShieldCheck",
        stroke_paths: &["M12,3 L19.5,6 V11.5 C19.5,16 16.5,19.4 12,21 C7.5,19.4 4.5,16 4.5,11.5 V6 Z M8.6,12 L11,14.4 L15.6,9.6"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Sliders",
        stroke_paths: &[SLIDERS_PATH],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Sort",
        stroke_paths: &["M8,19 V5 M8,5 L4.5,8.5 M8,5 L11.5,8.5 M16,5 V19 M16,19 L12.5,15.5 M16,19 L19.5,15.5"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Trash",
        stroke_paths: &["M4,7 H20 M10,11 V16 M14,11 V16 M6,7 L7,19 A2,2 0 0 0 9,21 H15 A2,2 0 0 0 17,19 L18,7 M9,7 V5 A1,1 0 0 1 10,4 H14 A1,1 0 0 1 15,5 V7"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Upload",
        stroke_paths: &["M12,16 V5 M7,9.5 L12,4.5 L17,9.5 M5,20 H19"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "User",
        stroke_paths: &["M8,8 A4,4 0 1 0 16,8 A4,4 0 1 0 8,8 Z M4.5,20 C4.5,16.2 7.7,14 12,14 C16.3,14 19.5,16.2 19.5,20"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "Wildcard",
        stroke_paths: &["M12,3.8 V20.2 M4.9,7.9 L19.1,16.1 M19.1,7.9 L4.9,16.1"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: true,
    },
    StaticIconDef {
        key: "LayoutDashboardSelected",
        stroke_paths: &[OVERVIEW_PATH],
        fill_paths: &[],
        stroke_width: 2.5,
        auto_mirror: false,
        is_core_51: false,
    },
    StaticIconDef {
        key: "AtSignSelected",
        stroke_paths: &[AT_SIGN_PATH],
        fill_paths: &[],
        stroke_width: 2.5,
        auto_mirror: false,
        is_core_51: false,
    },
    StaticIconDef {
        key: "InboxSelected",
        stroke_paths: &[INBOX_PATH],
        fill_paths: &[],
        stroke_width: 2.5,
        auto_mirror: false,
        is_core_51: false,
    },
    StaticIconDef {
        key: "SlidersHorizontalSelected",
        stroke_paths: &[SLIDERS_PATH],
        fill_paths: &[],
        stroke_width: 2.5,
        auto_mirror: false,
        is_core_51: false,
    },
    StaticIconDef {
        key: "SettingsSelected",
        stroke_paths: &[SETTINGS_PATH],
        fill_paths: &[],
        stroke_width: 2.5,
        auto_mirror: false,
        is_core_51: false,
    },
    StaticIconDef {
        key: "ChartCurve",
        stroke_paths: &["M3.5,18.5 C6.5,18.5 7,8.5 10.5,8.5 C13.5,8.5 14,14.5 16.5,14.5 C18.5,14.5 19.5,9.5 20.5,6.5"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: false,
    },
    StaticIconDef {
        key: "ChartBars",
        stroke_paths: &["M5,19 V12 M10,19 V7 M15,19 V14 M20,19 V5"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: false,
    },
    StaticIconDef {
        key: "ShieldOff",
        stroke_paths: &["M12,3 L19.5,6 V11.5 C19.5,16 16.5,19.4 12,21 C7.5,19.4 4.5,16 4.5,11.5 V6 Z M4,4 L20,20"],
        fill_paths: &[],
        stroke_width: 2.0,
        auto_mirror: false,
        is_core_51: false,
    },
];

impl StaticIconDef {
    fn to_spec(&self) -> IconVectorSpec {
        IconVectorSpec {
            key: self.key.to_string(),
            stroke_paths: self.stroke_paths.iter().map(|s| (*s).to_string()).collect(),
            fill_paths: self.fill_paths.iter().map(|s| (*s).to_string()).collect(),
            stroke_width: self.stroke_width,
            auto_mirror: self.auto_mirror,
            is_core_51: self.is_core_51,
        }
    }
}

/// Resolves legacy/convenience icon aliases to their canonical Nythe Line key.
pub fn resolve_icon_alias(key: &str) -> String {
    match key.trim().to_ascii_lowercase().as_str() {
        "layoutdashboard" => "Overview".to_string(),
        "slidershorizontal" => "Sliders".to_string(),
        "passkey" | "keyround" => "Key".to_string(),
        "refreshcw" | "rotateccw" => "Refresh".to_string(),
        "plus" => "Add".to_string(),
        "sparkles" => "Wildcard".to_string(),
        "pausecircle" => "Pause".to_string(),
        "playcircle" => "Play".to_string(),
        "trash2" => "Trash".to_string(),
        "x" => "Close".to_string(),
        "usercog" => "User".to_string(),
        "edit3" => "Edit".to_string(),
        "moonstar" => "Moon".to_string(),
        "cpu" => "Device".to_string(),
        "externallink" => "External".to_string(),
        "clipboardpaste" => "Paste".to_string(),
        "mailcheck" => "CheckCircle".to_string(),
        "arrowupdown" => "Sort".to_string(),
        _ => key.trim().to_string(),
    }
}

/// Returns the complete vector icon catalog owned by Rust.
pub fn icon_catalog() -> Vec<IconVectorSpec> {
    ICON_CATALOG.iter().map(StaticIconDef::to_spec).collect()
}

/// Looks up a single icon specification by canonical key or alias (case-insensitive).
pub fn icon_spec(key: &str) -> Option<IconVectorSpec> {
    let canonical = resolve_icon_alias(key);
    ICON_CATALOG
        .iter()
        .find(|d| d.key.eq_ignore_ascii_case(&canonical))
        .map(StaticIconDef::to_spec)
}

/// Returns the canonical list of the 51 core Nythe Line icon keys in alphabetical order.
pub fn core_fifty_one_keys() -> Vec<String> {
    ICON_CATALOG
        .iter()
        .filter(|d| d.is_core_51)
        .map(|d| d.key.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn core_set_has_exact_fifty_one_unique_icons() {
        let core = core_fifty_one_keys();
        assert_eq!(core.len(), 51);
        let unique: HashSet<&str> = core.iter().map(String::as_str).collect();
        assert_eq!(unique.len(), 51);
    }

    #[test]
    fn every_catalog_entry_has_valid_svg_path_and_stroke_width() {
        let cat = icon_catalog();
        assert_eq!(cat.len(), 74);
        let mut seen = HashSet::new();
        for icon in &cat {
            assert!(
                seen.insert(icon.key.as_str()),
                "duplicate icon {}",
                icon.key
            );
            assert!(
                !icon.stroke_paths.is_empty() || !icon.fill_paths.is_empty(),
                "empty icon {}",
                icon.key
            );
            assert!(
                (1.5..=3.0).contains(&icon.stroke_width),
                "unexpected stroke width {} on {}",
                icon.stroke_width,
                icon.key
            );
            for d in icon.stroke_paths.iter().chain(icon.fill_paths.iter()) {
                assert!(
                    d.starts_with('M'),
                    "path for {} must start with moveto M",
                    icon.key
                );
            }
        }
    }

    #[test]
    fn directional_icons_enable_rtl_auto_mirror() {
        let expected = [
            "ArrowLeft",
            "ChevronRight",
            "Forward",
            "Reply",
            "Send",
            "LogOut",
        ];
        for key in expected {
            let spec = icon_spec(key).expect(key);
            assert!(spec.auto_mirror, "{key} must enable auto_mirror");
        }
        assert!(!icon_spec("Settings").unwrap().auto_mirror);
    }

    #[test]
    fn alias_and_selected_lookup_works() {
        assert_eq!(icon_spec("LayoutDashboard").unwrap().key, "Overview");
        assert_eq!(icon_spec("Trash2").unwrap().key, "Trash");
        assert_eq!(icon_spec("passkey").unwrap().key, "Key");
        assert!((icon_spec("AtSignSelected").unwrap().stroke_width - 2.5).abs() < 0.001);
        assert!((icon_spec("NytheMark").unwrap().stroke_width - 1.85).abs() < 0.001);
        assert!(icon_spec("DoesNotExist").is_none());
    }
}
