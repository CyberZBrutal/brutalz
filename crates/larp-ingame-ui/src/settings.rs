#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum When {
    Now,
    Reset,
    Start,
}

impl When {
    pub fn badge(self) -> &'static str {
        match self {
            When::Now => "Live",
            When::Reset => "Resets frame",
            When::Start => "Restart needed",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tab {
    Quick,
    Upscaling,
    Display,
    Controls,
}

impl Tab {
    pub const ALL: [Tab; 4] = [Tab::Quick, Tab::Upscaling, Tab::Display, Tab::Controls];

    pub fn label(self) -> &'static str {
        match self {
            Tab::Quick => "Quick",
            Tab::Upscaling => "Upscaling & FG",
            Tab::Display => "Display & HDR",
            Tab::Controls => "Controls & HUD",
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn step(self, delta: i32) -> Tab {
        let n = Tab::ALL.len() as i32;
        Tab::ALL[(self.index() as i32 + delta).rem_euclid(n) as usize]
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SettingId {
    Upscaler,
    UpscaleQuality,
    DlssPreset,
    RayReconstruction,
    RrMode,
    FrameGen,
    Dlss5,
    Dlss5Scale,
    Dlss5Strength,
    Dlss5Mode,
    Dlss5Passes,
    StreamlineFg,
    Reflex,
    RtQuality,
    Refresh,
    Hdr,
    HdrPeak,
    Sharpening,
    TextureDetail,
    MotionBlur,
    NightLight,
    Vignette,
    Weather,
    PerfHud,
    Prompts,
    ReduceMotion,
    BootHint,
    MenuStyle,
    PadChord,
}

pub const SETTING_COUNT: usize = 29;

impl SettingId {
    pub const ALL: [SettingId; SETTING_COUNT] = [
        SettingId::Upscaler,
        SettingId::UpscaleQuality,
        SettingId::DlssPreset,
        SettingId::RayReconstruction,
        SettingId::RrMode,
        SettingId::FrameGen,
        SettingId::Dlss5,
        SettingId::Dlss5Scale,
        SettingId::Dlss5Strength,
        SettingId::Dlss5Mode,
        SettingId::Dlss5Passes,
        SettingId::StreamlineFg,
        SettingId::Reflex,
        SettingId::RtQuality,
        SettingId::Refresh,
        SettingId::Hdr,
        SettingId::HdrPeak,
        SettingId::Sharpening,
        SettingId::TextureDetail,
        SettingId::MotionBlur,
        SettingId::NightLight,
        SettingId::Vignette,
        SettingId::Weather,
        SettingId::PerfHud,
        SettingId::Prompts,
        SettingId::ReduceMotion,
        SettingId::BootHint,
        SettingId::MenuStyle,
        SettingId::PadChord,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn spec(self) -> &'static SettingSpec {
        &CATALOG[self.index()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Toggle,
    Choice,
    Slider,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SettingSpec {
    pub id: SettingId,
    pub label: &'static str,
    pub home: Tab,
    pub quick: bool,
    pub advanced: bool,
    pub when: When,
    pub control: Control,
    pub options: &'static [&'static str],
    pub default: u8,
    pub blurb: [&'static str; 2],
}

pub mod value {
    pub const OFF: u8 = 0;
    pub const ON: u8 = 1;
    pub const UPSCALER_DLSS: u8 = 0;
    pub const DLSS5_PRE_SR: u8 = 1;
    pub const FG_OFF: u8 = 0;
    pub const FG_2X: u8 = 1;
    pub const FG_3X: u8 = 2;
    pub const FG_4X: u8 = 3;
    pub const FG_6X: u8 = 5;
    pub const RT_STOCK: u8 = 0;
    pub const RT_CRISP: u8 = 1;
    pub const RT_MAX: u8 = 2;
    pub const RT_AUTO: u8 = 3;
    pub const FPS_UNLIMITED: u8 = 0;
    pub const FPS_30: u8 = 1;
    pub const FPS_40: u8 = 2;
    pub const FPS_60: u8 = 3;
    pub const FPS_120: u8 = 4;
    pub const FPS_240: u8 = 5;
    pub const WEATHER_STORY: u8 = 0;
    pub const WEATHER_VARIED: u8 = 1;
    pub const WEATHER_GAME: u8 = 2;
    pub const HUD_OFF: u8 = 0;
    pub const HUD_COMPACT: u8 = 1;
    pub const HUD_EXPANDED: u8 = 2;
    pub const PROMPTS_AUTO: u8 = 0;
    pub const PROMPTS_XBOX: u8 = 1;
    pub const PROMPTS_PLAYSTATION: u8 = 2;
    pub const PROMPTS_KEYBOARD: u8 = 3;
    pub const STYLE_QUICK: u8 = 0;
    pub const STYLE_CLASSIC: u8 = 1;
}

const OFF_ON: &[&str] = &["Off", "On"];
pub const CUSTOM: &str = "Custom";

/// DLSS 5 Mode while Pre-SR is picked and cannot run.
pub const PRE_SR_AS_FINAL: &str = "Pre-SR (as Final)";

pub const CATALOG: [SettingSpec; SETTING_COUNT] = [
    SettingSpec {
        id: SettingId::Upscaler,
        label: "Upscaler",
        home: Tab::Upscaling,
        quick: true,
        advanced: false,
        when: When::Reset,
        control: Control::Choice,
        options: &["DLSS", "FSR", "XeSS", "Off"],
        default: 0,
        blurb: [
            "Draws fewer pixels, then rebuilds a sharp full-size image.",
            "Off keeps the game's own scaler; DLSS suits NVIDIA.",
        ],
    },
    SettingSpec {
        id: SettingId::UpscaleQuality,
        label: "Upscale Quality",
        home: Tab::Upscaling,
        quick: true,
        advanced: false,
        when: When::Reset,
        control: Control::Choice,
        options: &["Performance", "Balanced", "Quality", "Native"],
        default: 0,
        blurb: [
            "How far below your screen's resolution the game is drawn.",
            "Performance gives the most frames; Native keeps every pixel.",
        ],
    },
    SettingSpec {
        id: SettingId::DlssPreset,
        label: "DLSS Preset",
        home: Tab::Upscaling,
        quick: false,
        advanced: true,
        when: When::Reset,
        control: Control::Choice,
        options: &["Preset J", "Preset K"],
        default: 1,
        blurb: [
            "Picks which NVIDIA image model cleans up the picture.",
            "Most players can leave this alone.",
        ],
    },
    SettingSpec {
        id: SettingId::RayReconstruction,
        label: "Ray Reconstruction",
        home: Tab::Upscaling,
        quick: true,
        advanced: false,
        when: When::Reset,
        control: Control::Toggle,
        options: OFF_ON,
        default: 0,
        blurb: [
            "Uses NVIDIA's AI to clean up ray-traced light and reflections.",
            "Needs DLSS as the upscaler.",
        ],
    },
    SettingSpec {
        id: SettingId::RrMode,
        label: "Ray Reconstruction Mode",
        home: Tab::Upscaling,
        quick: false,
        advanced: true,
        when: When::Reset,
        control: Control::Choice,
        options: &["Auto", "Native", "Quality", "Balanced", "Performance", "Ultra Perf"],
        default: 0,
        blurb: [
            "How sharp the picture is while Ray Reconstruction runs.",
            "Auto follows Upscale Quality.",
        ],
    },
    SettingSpec {
        id: SettingId::FrameGen,
        label: "Frame Generation",
        home: Tab::Upscaling,
        quick: true,
        advanced: false,
        when: When::Reset,
        control: Control::Choice,
        options: &["Off", "2×", "3×", "4×", "5×", "6×"],
        default: 0,
        blurb: [
            "Adds extra frames between real ones so motion looks smoother.",
            "Adds a little input delay, so it works best above 60 FPS.",
        ],
    },
    // brutalz: DLSS 5 neural rendering (`neural_rendering`, `neural_rendering_scale`), live in Quick too.
    SettingSpec {
        id: SettingId::Dlss5,
        label: "DLSS 5",
        home: Tab::Upscaling,
        quick: true,
        advanced: false,
        when: When::Now,
        control: Control::Toggle,
        options: OFF_ON,
        default: 0,
        blurb: [
            "NVIDIA's neural rendering re-lights each frame after DLSS.",
            "Needs DLSS and its files (larp-launcher). F3 switches it too.",
        ],
    },
    SettingSpec {
        id: SettingId::Dlss5Scale,
        label: "DLSS 5 Resolution",
        home: Tab::Upscaling,
        quick: true,
        advanced: false,
        when: When::Now,
        control: Control::Choice,
        options: &["25%", "50%", "75%", "100%"],
        default: 3,
        blurb: [
            "The size DLSS 5's model works at; the screen keeps its own.",
            "Lower is faster, with less fine detail.",
        ],
    },
    SettingSpec {
        id: SettingId::Dlss5Strength,
        label: "DLSS 5 Strength",
        home: Tab::Upscaling,
        quick: true,
        advanced: false,
        when: When::Now,
        control: Control::Slider,
        options: &["1.0", "1.5", "2.0", "2.5", "3.0", "3.5", "4.0", "4.5", "5.0"],
        default: 0,
        blurb: [
            "How strongly DLSS 5 changes the light; 1.0 is the model's own.",
            "Higher multiplies each change; 5.0 is very strong.",
        ],
    },
    SettingSpec {
        id: SettingId::Dlss5Mode,
        label: "DLSS 5 Mode",
        home: Tab::Upscaling,
        quick: true,
        advanced: false,
        when: When::Now,
        control: Control::Choice,
        options: &["Final", "Pre-SR (Recommended)", "Pre Post NR Hybrid"],
        default: 1,
        blurb: [
            "Final: after DLSS upscales. Pre-SR: before, at render size.",
            "Hybrid (experimental): Pre-SR's passes, then one after.",
        ],
    },
    SettingSpec {
        id: SettingId::Dlss5Passes,
        label: "DLSS 5 Passes",
        home: Tab::Upscaling,
        quick: true,
        advanced: false,
        when: When::Now,
        control: Control::Choice,
        options: &["1x", "2x", "3x"],
        default: 0,
        blurb: [
            "DLSS 5 runs again on what it gave. Pre-SR: all at the",
            "render size, then upscaled. Each pass costs like the first.",
        ],
    },
    SettingSpec {
        id: SettingId::StreamlineFg,
        label: "Streamline Frame Gen",
        home: Tab::Upscaling,
        quick: false,
        advanced: false,
        when: When::Start,
        control: Control::Toggle,
        options: OFF_ON,
        default: 0,
        blurb: [
            "Sends DLSS frame generation through NVIDIA Streamline.",
            "Takes effect the next time the game starts.",
        ],
    },
    SettingSpec {
        id: SettingId::Reflex,
        label: "NVIDIA Reflex",
        home: Tab::Upscaling,
        quick: true,
        advanced: false,
        when: When::Now,
        control: Control::Choice,
        options: &["Off", "On", "On + Boost"],
        default: 1,
        blurb: [
            "Cuts the delay between pressing a button and seeing it happen.",
            "Boost goes a bit further at the cost of a little more power.",
        ],
    },
    SettingSpec {
        id: SettingId::RtQuality,
        label: "RT denoiser tuning",
        home: Tab::Display,
        quick: false,
        advanced: false,
        when: When::Start,
        control: Control::Choice,
        options: &["Default (stock)", "Crisp", "Max", "Auto"],
        default: 0,
        blurb: [
            "Fine-tunes how ray-traced lighting is cleaned up each frame.",
            "Default keeps the stock look; Crisp and Max look sharper.",
        ],
    },
    SettingSpec {
        id: SettingId::Refresh,
        label: "Frame Rate Limit",
        home: Tab::Display,
        quick: true,
        advanced: false,
        when: When::Now,
        control: Control::Choice,
        options: &["Unlimited", "30 FPS", "40 FPS", "60 FPS", "120 FPS", "240 FPS"],
        default: 0,
        blurb: [
            "Caps the frames shown each second, generated ones too.",
            "120 with 3x is 40 drawn by the game, never under 30.",
        ],
    },
    SettingSpec {
        id: SettingId::Hdr,
        label: "HDR Output",
        home: Tab::Display,
        quick: false,
        advanced: false,
        when: When::Reset,
        control: Control::Toggle,
        options: OFF_ON,
        default: 1,
        blurb: [
            "Brighter highlights and richer colour on an HDR screen.",
            "Turn it on only if your display supports HDR.",
        ],
    },
    SettingSpec {
        id: SettingId::HdrPeak,
        label: "HDR Peak Brightness",
        home: Tab::Display,
        quick: true,
        advanced: false,
        when: When::Now,
        control: Control::Slider,
        options: &["400 nits", "600 nits", "800 nits", "1000 nits", "1400 nits"],
        default: 3,
        blurb: [
            "Tells the game how bright your screen can get.",
            "Match your display so highlights neither clip nor look dull.",
        ],
    },
    SettingSpec {
        id: SettingId::Sharpening,
        label: "Sharpening",
        home: Tab::Display,
        quick: true,
        advanced: false,
        when: When::Now,
        control: Control::Slider,
        options: &["Off", "0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8", "0.9", "1.0"],
        default: 0,
        blurb: [
            "Makes the upscaled picture look crisper.",
            "Too much can make edges look harsh.",
        ],
    },
    SettingSpec {
        id: SettingId::TextureDetail,
        label: "Texture Detail",
        home: Tab::Display,
        quick: true,
        advanced: false,
        when: When::Now,
        control: Control::Choice,
        options: &["Full", "1 level down", "2 levels down"],
        default: 0,
        blurb: [
            "Lower detail frees video memory and steadies the frame rate.",
            "Use it when the VRAM bar fills; Full looks sharpest.",
        ],
    },
    SettingSpec {
        id: SettingId::MotionBlur,
        label: "Motion Blur",
        home: Tab::Display,
        quick: true,
        advanced: false,
        when: When::Reset,
        control: Control::Toggle,
        options: OFF_ON,
        default: 1,
        blurb: [
            "Smears fast movement the way a camera would.",
            "Turn it off for a crisper picture in motion.",
        ],
    },
    // brutalz: the title's own exposure at night, and the dark edges of its picture (`larp_hle::picture`).
    SettingSpec {
        id: SettingId::NightLight,
        label: "Night Light",
        home: Tab::Display,
        quick: false,
        advanced: false,
        when: When::Now,
        control: Control::Slider,
        options: &["Off", "+0.5", "+1.0", "+1.5", "+2.0", "+2.5", "+3.0"],
        default: value::OFF,
        blurb: [
            "A brighter night. Lamps and sky keep their shape.",
            "It comes at dusk and goes at dawn. The day stays the same.",
        ],
    },
    SettingSpec {
        id: SettingId::Vignette,
        label: "Vignette",
        home: Tab::Display,
        quick: false,
        advanced: false,
        when: When::Now,
        control: Control::Toggle,
        options: OFF_ON,
        default: value::ON,
        blurb: [
            "The game darkens the edges of the picture, mostly the bottom.",
            "Off takes that away. Aiming and speed keep theirs.",
        ],
    },
    // brutalz: the weather's fixes, or larp-more-better's varied weather (`LARP_WEATHER`).
    SettingSpec {
        id: SettingId::Weather,
        label: "Weather",
        home: Tab::Display,
        quick: false,
        advanced: false,
        when: When::Start,
        control: Control::Choice,
        options: &["Story", "Varied", "Game's own"],
        default: value::WEATHER_STORY,
        blurb: [
            "Story: your chapter's weather, unstuck, and rain that falls.",
            "Varied: more clouds, rain and storms. Missions keep theirs.",
        ],
    },
    SettingSpec {
        id: SettingId::PerfHud,
        label: "Perf HUD",
        home: Tab::Controls,
        quick: true,
        advanced: false,
        when: When::Now,
        control: Control::Choice,
        options: &["Off", "Compact", "Expanded"],
        default: value::HUD_COMPACT,
        blurb: [
            "Shows frame rate and frame time on screen while you play.",
            "Press F9 to cycle it at any time.",
        ],
    },
    SettingSpec {
        id: SettingId::Prompts,
        label: "Button Prompts",
        home: Tab::Controls,
        quick: false,
        advanced: false,
        when: When::Now,
        control: Control::Choice,
        options: &["Auto", "Xbox", "PlayStation", "Keyboard"],
        default: 0,
        blurb: [
            "Chooses which button icons the game shows.",
            "Auto follows the controller or keyboard you used last.",
        ],
    },
    SettingSpec {
        id: SettingId::ReduceMotion,
        label: "Reduce Motion",
        home: Tab::Controls,
        quick: false,
        advanced: false,
        when: When::Now,
        control: Control::Toggle,
        options: OFF_ON,
        default: 0,
        blurb: [
            "Turns off the sliding and fading animations in this menu.",
            "Changes apply straight away.",
        ],
    },
    SettingSpec {
        id: SettingId::BootHint,
        label: "Boot Hint",
        home: Tab::Controls,
        quick: false,
        advanced: true,
        when: When::Now,
        control: Control::Toggle,
        options: OFF_ON,
        default: 1,
        blurb: [
            "Shows a short reminder of the menu keys when the game starts.",
            "It hides itself after a few seconds.",
        ],
    },
    SettingSpec {
        id: SettingId::MenuStyle,
        label: "In-game menu style",
        home: Tab::Controls,
        quick: false,
        advanced: false,
        when: When::Now,
        control: Control::Choice,
        options: &["Quick side panel", "Classic full menu"],
        default: 0,
        blurb: [
            "Picks which menu F10 and the controller chord open.",
            "Classic opens the full settings menu.",
        ],
    },
    SettingSpec {
        id: SettingId::PadChord,
        label: "Controller Menu Chord",
        home: Tab::Controls,
        quick: false,
        advanced: false,
        when: When::Now,
        control: Control::Toggle,
        options: OFF_ON,
        default: 0,
        blurb: [
            "Off: Start and Select act instantly; F10 opens this menu.",
            "On: Start+Select also opens it, with a short wait on each press.",
        ],
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Settings {
    values: [u8; SETTING_COUNT],
    unknown: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self::defaults()
    }
}

impl Settings {
    pub fn defaults() -> Self {
        Self {
            values: CATALOG.map(|s| s.default),
            unknown: 0,
        }
    }

    pub fn get(&self, id: SettingId) -> u8 {
        self.values[id.index()]
    }

    /// The value the host is known to hold, or `None` when it holds a choice this menu cannot show.
    pub fn known(&self, id: SettingId) -> Option<u8> {
        self.is_known(id).then(|| self.get(id))
    }

    pub fn is_known(&self, id: SettingId) -> bool {
        self.unknown & (1 << id.index()) == 0
    }

    /// Marks the host's value as a choice outside this menu's options, so it is shown and kept as is.
    pub fn with_unknown(mut self, id: SettingId) -> Self {
        self.values[id.index()] = 0;
        self.unknown |= 1 << id.index();
        self
    }

    pub fn is_on(&self, id: SettingId) -> bool {
        self.get(id) != value::OFF
    }

    pub fn set(&mut self, id: SettingId, v: u8) -> bool {
        let max = id.spec().options.len() as u8 - 1;
        let v = v.min(max);
        let changed = self.values[id.index()] != v || !self.is_known(id);
        self.values[id.index()] = v;
        self.unknown &= !(1 << id.index());
        changed
    }

    pub fn with(mut self, id: SettingId, v: u8) -> Self {
        self.set(id, v);
        self
    }

    pub fn label(&self, id: SettingId) -> &'static str {
        if !self.is_known(id) {
            return CUSTOM;
        }
        if id == SettingId::Dlss5Mode && self.get(id) == value::DLSS5_PRE_SR && !self.pre_sr_can() {
            return PRE_SR_AS_FINAL;
        }
        id.spec().options[self.get(id) as usize]
    }

    /// DLSS 5 goes before the upscaler only where that is DLSS without Ray Reconstruction; elsewhere Pre-SR runs as Final. A
    /// choice this menu cannot show is not judged.
    fn pre_sr_can(&self) -> bool {
        self.known(SettingId::RayReconstruction) != Some(value::ON)
            && self.known(SettingId::Upscaler).is_none_or(|u| u == value::UPSCALER_DLSS)
    }

    pub fn stepped(&self, id: SettingId, delta: i32, wrap: bool) -> u8 {
        let n = id.spec().options.len() as i32;
        if !self.is_known(id) {
            return if delta > 0 { 0 } else { (n - 1) as u8 };
        }
        let v = self.get(id) as i32 + delta;
        if wrap {
            v.rem_euclid(n) as u8
        } else {
            v.clamp(0, n - 1) as u8
        }
    }
}

pub const MAX_ROWS: usize = SETTING_COUNT;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rows {
    ids: [SettingId; MAX_ROWS],
    len: usize,
}

impl Rows {
    pub fn for_tab(tab: Tab, advanced: bool) -> Self {
        let mut ids = [SettingId::Upscaler; MAX_ROWS];
        let mut len = 0;
        for s in &CATALOG {
            let on_tab = match tab {
                Tab::Quick => s.quick,
                t => s.home == t,
            };
            if on_tab && (advanced || !s.advanced) {
                ids[len] = s.id;
                len += 1;
            }
        }
        Self { ids, len }
    }

    pub fn as_slice(&self) -> &[SettingId] {
        &self.ids[..self.len]
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_is_indexed_by_id() {
        for (i, s) in CATALOG.iter().enumerate() {
            assert_eq!(s.id.index(), i);
            assert_eq!(SettingId::ALL[i], s.id);
            assert!((s.default as usize) < s.options.len());
            if s.control == Control::Toggle {
                assert_eq!(s.options, OFF_ON);
            }
        }
    }

    #[test]
    fn every_tab_has_rows_and_quick_holds_sixteen() {
        for tab in Tab::ALL {
            for advanced in [false, true] {
                let rows = Rows::for_tab(tab, advanced);
                assert!(!rows.is_empty() && rows.len() <= 16, "{tab:?} {advanced}");
            }
        }
        assert_eq!(Rows::for_tab(Tab::Quick, false).len(), 16);
    }

    #[test]
    fn the_quick_tab_holds_only_rows_that_apply_without_a_restart() {
        for advanced in [false, true] {
            for &id in Rows::for_tab(Tab::Quick, advanced).as_slice() {
                assert_ne!(id.spec().when, When::Start, "{id:?}");
            }
        }
        let quick = Rows::for_tab(Tab::Quick, false);
        assert_eq!(
            quick.as_slice(),
            &[
                SettingId::Upscaler,
                SettingId::UpscaleQuality,
                SettingId::RayReconstruction,
                SettingId::FrameGen,
                SettingId::Dlss5,
                SettingId::Dlss5Scale,
                SettingId::Dlss5Strength,
                SettingId::Dlss5Mode,
                SettingId::Dlss5Passes,
                SettingId::Reflex,
                SettingId::Refresh,
                SettingId::HdrPeak,
                SettingId::Sharpening,
                SettingId::TextureDetail,
                SettingId::MotionBlur,
                SettingId::PerfHud,
            ]
        );
        assert!(Rows::for_tab(Tab::Upscaling, false).as_slice().contains(&SettingId::StreamlineFg));
        assert!(Rows::for_tab(Tab::Display, false).as_slice().contains(&SettingId::RtQuality));
        assert!(Rows::for_tab(Tab::Upscaling, true).as_slice().contains(&SettingId::RrMode));
        assert!(!Rows::for_tab(Tab::Upscaling, false).as_slice().contains(&SettingId::RrMode));
    }

    #[test]
    fn the_new_live_rows_carry_their_choices_and_timing() {
        assert_eq!(SettingId::TextureDetail.spec().options, &["Full", "1 level down", "2 levels down"]);
        assert_eq!(SettingId::TextureDetail.spec().when, When::Now);
        assert_eq!(SettingId::MotionBlur.spec().when, When::Reset);
        assert_eq!(SettingId::MotionBlur.spec().control, Control::Toggle);
        assert_eq!(SettingId::RrMode.spec().options.len(), 6);
        assert_eq!(SettingId::RrMode.spec().home, Tab::Upscaling);
        assert_eq!(SettingId::Refresh.spec().when, When::Now);
        assert_eq!(SettingId::Reflex.spec().when, When::Now);
        assert_eq!(SettingId::UpscaleQuality.spec().when, When::Reset);
    }

    #[test]
    fn simple_mode_hides_only_advanced_rows() {
        let simple = Rows::for_tab(Tab::Upscaling, false);
        let advanced = Rows::for_tab(Tab::Upscaling, true);
        assert!(!simple.as_slice().contains(&SettingId::DlssPreset));
        assert!(advanced.as_slice().contains(&SettingId::DlssPreset));
        assert!(simple.as_slice().contains(&SettingId::StreamlineFg));
    }

    #[test]
    fn set_clamps_and_steps_wrap_or_stop() {
        let mut s = Settings::defaults();
        assert!(s.set(SettingId::FrameGen, 9));
        assert_eq!(s.get(SettingId::FrameGen), value::FG_6X);
        assert_eq!(s.stepped(SettingId::FrameGen, 1, true), value::FG_OFF);
        assert_eq!(s.stepped(SettingId::FrameGen, 1, false), value::FG_6X);
        assert!(!s.set(SettingId::FrameGen, value::FG_6X));
    }

    #[test]
    fn frame_generation_steps_live_from_2x_to_4x_and_up_to_6x() {
        let mut s = Settings::defaults().with(SettingId::FrameGen, value::FG_2X);
        assert_eq!(s.label(SettingId::FrameGen), "2×");
        let to = s.stepped(SettingId::FrameGen, 2, false);
        assert_eq!(to, value::FG_4X);
        assert!(s.set(SettingId::FrameGen, to));
        assert_eq!(s.label(SettingId::FrameGen), "4×");
        assert_eq!(s.stepped(SettingId::FrameGen, 9, false), value::FG_6X);
        assert_eq!(SettingId::FrameGen.spec().options, &["Off", "2×", "3×", "4×", "5×", "6×"]);
    }

    #[test]
    fn an_unknown_host_value_reads_custom_and_any_edit_replaces_it() {
        let s = Settings::defaults().with_unknown(SettingId::Refresh);
        assert_eq!(s.label(SettingId::Refresh), CUSTOM);
        assert_eq!(s.known(SettingId::Refresh), None);
        assert_eq!(s.stepped(SettingId::Refresh, 1, false), 0);
        assert_eq!(s.stepped(SettingId::Refresh, -1, false), value::FPS_240);
        let mut edited = s;
        assert!(edited.set(SettingId::Refresh, s.get(SettingId::Refresh)));
        assert_eq!(edited.known(SettingId::Refresh), Some(value::FPS_UNLIMITED));
        assert_eq!(edited.label(SettingId::Refresh), "Unlimited");
        assert_ne!(s, edited);
    }

    #[test]
    fn dlss_5_mode_says_when_pre_sr_runs_as_final() {
        let mode = |s: Settings| s.label(SettingId::Dlss5Mode);
        let s = Settings::defaults();
        assert_eq!(mode(s), "Pre-SR (Recommended)");
        let rr = s.with(SettingId::RayReconstruction, value::ON);
        assert_eq!(mode(rr), PRE_SR_AS_FINAL);
        assert_eq!(rr.get(SettingId::Dlss5Mode), value::DLSS5_PRE_SR, "what was picked stays");
        assert_eq!(mode(s.with(SettingId::Upscaler, 1)), PRE_SR_AS_FINAL);
        assert_eq!(mode(s.with_unknown(SettingId::Upscaler)), "Pre-SR (Recommended)");
        assert_eq!(mode(rr.with(SettingId::Dlss5Mode, 0)), "Final");
        assert_eq!(mode(rr.with(SettingId::Dlss5Mode, 2)), "Pre Post NR Hybrid");
    }

    #[test]
    fn defaults_match_what_the_game_runs_with_nothing_saved() {
        let s = Settings::defaults();
        assert_eq!(s.label(SettingId::FrameGen), "Off");
        assert_eq!(s.label(SettingId::UpscaleQuality), "Performance");
        assert_eq!(s.label(SettingId::MenuStyle), "Quick side panel");
        assert_eq!(SettingId::Upscaler.spec().options[3], "Off");
        assert_eq!(s.get(SettingId::PadChord), value::OFF, "Start and Select pass straight through");
    }

    #[test]
    fn the_controller_chord_is_a_live_controls_toggle() {
        let spec = SettingId::PadChord.spec();
        assert_eq!(spec.label, "Controller Menu Chord");
        assert_eq!((spec.home, spec.when, spec.control), (Tab::Controls, When::Now, Control::Toggle));
        assert!(Rows::for_tab(Tab::Controls, false).as_slice().contains(&SettingId::PadChord));
        assert!(!Rows::for_tab(Tab::Quick, true).as_slice().contains(&SettingId::PadChord));
        assert!(spec.blurb[0].contains("F10") && spec.blurb[1].contains("Start+Select"));
    }

    #[test]
    fn badges_never_promise_instant_apply_for_reset_or_start() {
        assert_eq!(When::Now.badge(), "Live");
        assert_eq!(When::Reset.badge(), "Resets frame");
        assert_eq!(When::Start.badge(), "Restart needed");
        assert_eq!(SettingId::StreamlineFg.spec().when, When::Start);
        assert_eq!(SettingId::RtQuality.spec().when, When::Start);
        assert_eq!(SettingId::Weather.spec().when, When::Start);
    }
}
