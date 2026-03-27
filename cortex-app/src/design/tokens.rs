//! Design system tokens matching TypeScript cortex-tokens.ts

/// Total sidebar width: 40px activity bar + 320px file tree + 8px splitter = 368px (from Figma)
pub const TOTAL_SIDEBAR_WIDTH: f32 = 368.0;

/// Activity bar width: 40px (from Figma)
pub const ACTIVITYBAR_WIDTH: f32 = 40.0;

/// File tree panel width: 320px (from Figma)
pub const FILE_TREE_WIDTH: f32 = 320.0;

pub struct NeutralScale {
    pub black: &'static str,
    pub v950: &'static str,
    pub v900: &'static str,
    pub v850: &'static str,
    pub v800: &'static str,
    pub v750: &'static str,
    pub v700: &'static str,
    pub v650: &'static str,
    pub v600: &'static str,
    pub v550: &'static str,
    pub v500: &'static str,
    pub v450: &'static str,
    pub v400: &'static str,
    pub v350: &'static str,
    pub v300: &'static str,
    pub v250: &'static str,
    pub v200: &'static str,
    pub v150: &'static str,
    pub v100: &'static str,
    pub v50: &'static str,
    pub white: &'static str,
}

pub const NEUTRAL: NeutralScale = NeutralScale {
    black: "#000000",
    v950: "#0A0A0A",
    v900: "#0D0D0D",
    v850: "#111111",
    v800: "#121212",
    v750: "#171717",
    v700: "#1A1A1A",
    v650: "#1E1E1E",
    v600: "#222222",
    v550: "#262626",
    v500: "#2A2A2A",
    v450: "#333333",
    v400: "#404040",
    v350: "#4D4D4D",
    v300: "#666666",
    v250: "#737373",
    v200: "#808080",
    v150: "#999999",
    v100: "#A0A0A0",
    v50: "#B3B3B3",
    white: "#FFFFFF",
};

pub struct LimeScale {
    pub v50: &'static str,
    pub v100: &'static str,
    pub v200: &'static str,
    pub v300: &'static str,
    pub v400: &'static str,
    pub v500: &'static str,
    pub v600: &'static str,
    pub v700: &'static str,
    pub v800: &'static str,
    pub v900: &'static str,
}

pub const LIME: LimeScale = LimeScale {
    v50: "#F7FFE5",
    v100: "#EEFFCC",
    v200: "#DDFF99",
    v300: "#CCFF66",
    v400: "#BBFF33",
    v500: "#B1FF22",
    v600: "#A5E600",
    v700: "#8FCC00",
    v800: "#739900",
    v900: "#5C7A00",
};

pub struct SuccessScale {
    pub v50: &'static str,
    pub v100: &'static str,
    pub v200: &'static str,
    pub v300: &'static str,
    pub v400: &'static str,
    pub v500: &'static str,
    pub v600: &'static str,
    pub v700: &'static str,
}

pub const SUCCESS: SuccessScale = SuccessScale {
    v50: "#ECFDF5",
    v100: "#D1FAE5",
    v200: "#A7F3D0",
    v300: "#6EE7B7",
    v400: "#34D399",
    v500: "#10B981",
    v600: "#059669",
    v700: "#047857",
};

pub struct ErrorScale {
    pub v50: &'static str,
    pub v100: &'static str,
    pub v200: &'static str,
    pub v300: &'static str,
    pub v400: &'static str,
    pub v500: &'static str,
    pub v600: &'static str,
    pub v700: &'static str,
}

pub const ERROR: ErrorScale = ErrorScale {
    v50: "#FEF2F2",
    v100: "#FEE2E2",
    v200: "#FECACA",
    v300: "#FCA5A5",
    v400: "#F87171",
    v500: "#EF4444",
    v600: "#DC2626",
    v700: "#B91C1C",
};

pub struct WarningScale {
    pub v50: &'static str,
    pub v100: &'static str,
    pub v200: &'static str,
    pub v300: &'static str,
    pub v400: &'static str,
    pub v500: &'static str,
    pub v600: &'static str,
    pub v700: &'static str,
}

pub const WARNING: WarningScale = WarningScale {
    v50: "#FFFBEB",
    v100: "#FEF3C7",
    v200: "#FDE68A",
    v300: "#FCD34D",
    v400: "#FBBF24",
    v500: "#F59E0B",
    v600: "#D97706",
    v700: "#B45309",
};

pub struct InfoScale {
    pub v50: &'static str,
    pub v100: &'static str,
    pub v200: &'static str,
    pub v300: &'static str,
    pub v400: &'static str,
    pub v500: &'static str,
    pub v600: &'static str,
    pub v700: &'static str,
}

pub const INFO: InfoScale = InfoScale {
    v50: "#EFF6FF",
    v100: "#DBEAFE",
    v200: "#BFDBFE",
    v300: "#93C5FD",
    v400: "#60A5FA",
    v500: "#3B82F6",
    v600: "#2563EB",
    v700: "#1D4ED8",
};

pub struct FigmaColors {
    pub bg: &'static str,
    pub surface: &'static str,
    pub elevated: &'static str,
    pub border: &'static str,
    pub border_hover: &'static str,
    pub border_strong: &'static str,
    pub border_alt: &'static str,
    pub text_secondary: &'static str,
    pub text_surface: &'static str,
    pub open_bg: &'static str,
}

pub const FIGMA: FigmaColors = FigmaColors {
    bg: "#141415",
    surface: "#1C1C1D",
    elevated: "#252528",
    border: "#2E2E31",
    border_hover: "#3C3C40",
    border_strong: "#4C4C4D",
    border_alt: "#4E4E54",
    text_secondary: "#8C8C8F",
    text_surface: "#FCFCFC",
    open_bg: "#E9E9EA",
};

pub struct ColorTokens {
    pub background: &'static str,
    pub background_secondary: &'static str,
    pub background_tertiary: &'static str,
    pub background_elevated: &'static str,
    pub foreground: &'static str,
    pub foreground_muted: &'static str,
    pub accent: &'static str,
    pub accent_hover: &'static str,
    pub accent_active: &'static str,
    pub accent_muted: &'static str,
    pub error: &'static str,
    pub warning: &'static str,
    pub success: &'static str,
    pub info: &'static str,
    pub border: &'static str,
    pub border_hover: &'static str,
}

pub const fn colors() -> ColorTokens {
    ColorTokens {
        background: "#141415",
        background_secondary: "#1C1C1D",
        background_tertiary: "#222222",
        background_elevated: "#252528",
        foreground: "#FCFCFC",
        foreground_muted: "#8C8C8F",
        accent: "#B1FF22",
        accent_hover: "#A5E600",
        accent_active: "#8FC200",
        accent_muted: "rgba(178, 255, 34, 0.15)",
        error: "#EF4444",
        warning: "#F59E0B",
        success: "#10B981",
        info: "#3B82F6",
        border: "#2E2E31",
        border_hover: "#3C3C40",
    }
}

pub struct SpacingTokens {
    pub zero: f32,
    pub px: f32,
    pub half: f32,
    pub one: f32,
    pub one_half: f32,
    pub two: f32,
    pub two_half: f32,
    pub three: f32,
    pub three_half: f32,
    pub four: f32,
    pub five: f32,
    pub six: f32,
    pub seven: f32,
    pub eight: f32,
    pub nine: f32,
    pub ten: f32,
    pub eleven: f32,
    pub twelve: f32,
    pub fourteen: f32,
    pub sixteen: f32,
    pub twenty: f32,
    pub twenty_four: f32,
    pub twenty_eight: f32,
    pub thirty_two: f32,
}

pub const fn spacing() -> SpacingTokens {
    SpacingTokens {
        zero: 0.0,
        px: 1.0,
        half: 2.0,
        one: 4.0,
        one_half: 6.0,
        two: 8.0,
        two_half: 10.0,
        three: 12.0,
        three_half: 14.0,
        four: 16.0,
        five: 20.0,
        six: 24.0,
        seven: 28.0,
        eight: 32.0,
        nine: 36.0,
        ten: 40.0,
        eleven: 44.0,
        twelve: 48.0,
        fourteen: 56.0,
        sixteen: 64.0,
        twenty: 80.0,
        twenty_four: 96.0,
        twenty_eight: 112.0,
        thirty_two: 128.0,
    }
}

pub struct FontSizeTokens {
    pub two_xs: f32,
    pub xs: f32,
    pub body: f32,
    pub sm: f32,
    pub base: f32,
    pub lg: f32,
    pub xl: f32,
    pub two_xl: f32,
    pub three_xl: f32,
    pub four_xl: f32,
    pub five_xl: f32,
}

pub const fn font_sizes() -> FontSizeTokens {
    FontSizeTokens {
        two_xs: 10.0,
        xs: 12.0,
        body: 13.0,
        sm: 14.0,
        base: 16.0,
        lg: 18.0,
        xl: 20.0,
        two_xl: 24.0,
        three_xl: 32.0,
        four_xl: 40.0,
        five_xl: 48.0,
    }
}

pub struct LineHeightTokens {
    pub none: f32,
    pub compact: f32,
    pub dense: f32,
    pub tight: f32,
    pub firm: f32,
    pub cozy: f32,
    pub snug: f32,
    pub mid: f32,
    pub normal: f32,
    pub relaxed: f32,
    pub loose: f32,
}

pub const fn line_heights() -> LineHeightTokens {
    LineHeightTokens {
        none: 1.0,
        compact: 1.1428,
        dense: 1.1667,
        tight: 1.2,
        firm: 1.25,
        cozy: 1.32,
        snug: 1.375,
        mid: 1.4286,
        normal: 1.5,
        relaxed: 1.625,
        loose: 1.75,
    }
}

pub struct FontWeightTokens {
    pub regular: u16,
    pub medium: u16,
    pub semibold: u16,
    pub bold: u16,
}

pub const fn font_weights() -> FontWeightTokens {
    FontWeightTokens {
        regular: 400,
        medium: 500,
        semibold: 600,
        bold: 700,
    }
}

pub struct RadiusTokens {
    pub none: f32,
    pub px: f32,
    pub two_xs: f32,
    pub three_xs: f32,
    pub xs: f32,
    pub component: f32,
    pub sm: f32,
    pub md: f32,
    pub input: f32,
    pub lg: f32,
    pub xl: f32,
    pub two_xl: f32,
    pub three_xl: f32,
    pub full: f32,
}

pub const fn radius() -> RadiusTokens {
    RadiusTokens {
        none: 0.0,
        px: 1.0,
        two_xs: 2.0,
        three_xs: 3.0,
        xs: 4.0,
        component: 5.0,
        sm: 6.0,
        md: 8.0,
        input: 10.0,
        lg: 12.0,
        xl: 16.0,
        two_xl: 16.0,
        three_xl: 16.0,
        full: 9999.0,
    }
}

pub struct IconSizeTokens {
    pub xs: f32,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub xl: f32,
    pub two_xl: f32,
    pub three_xl: f32,
}

pub const fn icon_sizes() -> IconSizeTokens {
    IconSizeTokens {
        xs: 12.0,
        sm: 16.0,
        md: 20.0,
        lg: 24.0,
        xl: 32.0,
        two_xl: 40.0,
        three_xl: 48.0,
    }
}

pub struct ZIndexTokens {
    pub base: i32,
    pub docked: i32,
    pub dropdown: i32,
    pub sticky: i32,
    pub banner: i32,
    pub overlay: i32,
    pub modal: i32,
    pub popover: i32,
    pub tooltip: i32,
    pub toast: i32,
    pub max: i32,
}

pub const fn z_indices() -> ZIndexTokens {
    ZIndexTokens {
        base: 0,
        docked: 10,
        dropdown: 100,
        sticky: 200,
        banner: 300,
        overlay: 400,
        modal: 500,
        popover: 600,
        tooltip: 700,
        toast: 800,
        max: 9999,
    }
}

pub struct DurationTokens {
    pub instant: u32,
    pub fast: u32,
    pub normal: u32,
    pub slow: u32,
    pub slower: u32,
}

pub const fn durations() -> DurationTokens {
    DurationTokens {
        instant: 50,
        fast: 100,
        normal: 200,
        slow: 300,
        slower: 500,
    }
}

pub struct DimensionTokens {
    pub input_sm: f32,
    pub input_md: f32,
    pub input_lg: f32,
    pub button_sm: f32,
    pub button_md: f32,
    pub button_lg: f32,
    pub tab: f32,
    pub titlebar: f32,
    pub statusbar: f32,
    pub navbar: f32,
    pub sidebar_sm: f32,
    pub sidebar_md: f32,
    pub sidebar_lg: f32,
    pub activitybar: f32,
    pub modal_sm: f32,
    pub modal_md: f32,
    pub modal_lg: f32,
    pub modal_xl: f32,
    pub scrollbar: f32,
}

pub const fn dimensions() -> DimensionTokens {
    DimensionTokens {
        input_sm: 32.0,
        input_md: 40.0,
        input_lg: 48.0,
        button_sm: 32.0,
        button_md: 40.0,
        button_lg: 48.0,
        tab: 44.0,
        titlebar: 48.0,
        statusbar: 24.0,
        navbar: 48.0,
        sidebar_sm: 220.0,
        sidebar_md: 280.0,
        sidebar_lg: 320.0,
        activitybar: 40.0,
        modal_sm: 400.0,
        modal_md: 560.0,
        modal_lg: 720.0,
        modal_xl: 900.0,
        scrollbar: 8.0,
    }
}

pub struct SyntaxTokens {
    pub keyword: &'static str,
    pub string: &'static str,
    pub number: &'static str,
    pub comment: &'static str,
    pub function_: &'static str,
    pub variable: &'static str,
    pub type_: &'static str,
    pub constant: &'static str,
    pub operator: &'static str,
    pub bracket: &'static str,
    pub property: &'static str,
    pub parameter: &'static str,
    pub purple: &'static str,
    pub orange: &'static str,
    pub cyan: &'static str,
    pub red: &'static str,
    pub green: &'static str,
    pub yellow: &'static str,
    pub blue: &'static str,
    pub tag: &'static str,
    pub attribute: &'static str,
    pub regex: &'static str,
    pub punctuation: &'static str,
}

pub const fn syntax() -> SyntaxTokens {
    SyntaxTokens {
        keyword: "#FEAB78",
        string: "#FFB7FA",
        number: "#8EFF96",
        comment: "rgba(255,255,255,0.5)",
        function_: "#66BFFF",
        variable: "#FFFFFF",
        type_: "#FEAB78",
        constant: "#FEAB78",
        operator: "#FFFFFF",
        bracket: "#FFFFFF",
        property: "#FFB7FA",
        parameter: "#FFFFFF",
        purple: "#C792EA",
        orange: "#FEAB78",
        cyan: "#89DDFF",
        red: "#FF5370",
        green: "#8EFF96",
        yellow: "#FFCB6B",
        blue: "#66BFFF",
        tag: "#FF5370",
        attribute: "#FFCB6B",
        regex: "#89DDFF",
        punctuation: "#FFFFFF",
    }
}

pub struct Tokens {
    pub colors: ColorTokens,
    pub spacing: SpacingTokens,
    pub font_sizes: FontSizeTokens,
    pub line_heights: LineHeightTokens,
    pub font_weights: FontWeightTokens,
    pub radius: RadiusTokens,
    pub icon_sizes: IconSizeTokens,
    pub z_indices: ZIndexTokens,
    pub durations: DurationTokens,
    pub dimensions: DimensionTokens,
}

pub const fn tokens() -> Tokens {
    Tokens {
        colors: colors(),
        spacing: spacing(),
        font_sizes: font_sizes(),
        line_heights: line_heights(),
        font_weights: font_weights(),
        radius: radius(),
        icon_sizes: icon_sizes(),
        z_indices: z_indices(),
        durations: durations(),
        dimensions: dimensions(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_tokens_match_expected() {
        let c = colors();
        assert_eq!(c.background, "#141415");
        assert_eq!(c.background_secondary, "#1C1C1D");
        assert_eq!(c.foreground, "#FCFCFC");
        assert_eq!(c.accent, "#B1FF22");
        assert_eq!(c.error, "#EF4444");
        assert_eq!(c.success, "#10B981");
        assert_eq!(c.warning, "#F59E0B");
        assert_eq!(c.info, "#3B82F6");
    }

    #[test]
    fn test_spacing_values_match_typescript() {
        let s = spacing();
        assert_eq!(s.zero, 0.0);
        assert_eq!(s.px, 1.0);
        assert_eq!(s.one, 4.0);
        assert_eq!(s.two, 8.0);
        assert_eq!(s.four, 16.0);
        assert_eq!(s.six, 24.0);
        assert_eq!(s.eight, 32.0);
        assert_eq!(s.twelve, 48.0);
        assert_eq!(s.sixteen, 64.0);
        assert_eq!(s.twenty_four, 96.0);
    }

    #[test]
    fn test_font_sizes_match_typescript() {
        let f = font_sizes();
        assert_eq!(f.two_xs, 10.0);
        assert_eq!(f.xs, 12.0);
        assert_eq!(f.body, 13.0);
        assert_eq!(f.sm, 14.0);
        assert_eq!(f.base, 16.0);
        assert_eq!(f.lg, 18.0);
        assert_eq!(f.xl, 20.0);
        assert_eq!(f.two_xl, 24.0);
        assert_eq!(f.three_xl, 32.0);
        assert_eq!(f.four_xl, 40.0);
        assert_eq!(f.five_xl, 48.0);
    }

    #[test]
    fn test_radius_values() {
        let r = radius();
        assert_eq!(r.none, 0.0);
        assert_eq!(r.xs, 4.0);
        assert_eq!(r.sm, 6.0);
        assert_eq!(r.md, 8.0);
        assert_eq!(r.lg, 12.0);
        assert_eq!(r.xl, 16.0);
        assert_eq!(r.full, 9999.0);
    }

    #[test]
    fn test_dimensions_match_typescript() {
        let d = dimensions();
        assert_eq!(d.input_sm, 32.0);
        assert_eq!(d.input_md, 40.0);
        assert_eq!(d.input_lg, 48.0);
        assert_eq!(d.button_sm, 32.0);
        assert_eq!(d.button_md, 40.0);
        assert_eq!(d.button_lg, 48.0);
        assert_eq!(d.tab, 44.0);
        assert_eq!(d.titlebar, 48.0);
        assert_eq!(d.statusbar, 24.0);
        assert_eq!(d.sidebar_md, 280.0);
        assert_eq!(d.activitybar, 40.0);
    }

    #[test]
    fn test_z_index_ordering() {
        let z = z_indices();
        assert!(z.base < z.docked);
        assert!(z.docked < z.dropdown);
        assert!(z.dropdown < z.sticky);
        assert!(z.sticky < z.banner);
        assert!(z.banner < z.overlay);
        assert!(z.overlay < z.modal);
        assert!(z.modal < z.popover);
        assert!(z.popover < z.tooltip);
        assert!(z.tooltip < z.toast);
        assert!(z.toast < z.max);
    }

    #[test]
    fn test_durations_match_typescript() {
        let d = durations();
        assert_eq!(d.instant, 50);
        assert_eq!(d.fast, 100);
        assert_eq!(d.normal, 200);
        assert_eq!(d.slow, 300);
        assert_eq!(d.slower, 500);
    }

    #[test]
    fn test_lime_accent_primary() {
        assert_eq!(LIME.v500, "#B1FF22");
        assert_eq!(LIME.v600, "#A5E600");
        assert_eq!(LIME.v700, "#8FCC00");
    }

    #[test]
    fn test_neutral_scale() {
        assert_eq!(NEUTRAL.black, "#000000");
        assert_eq!(NEUTRAL.white, "#FFFFFF");
        assert_eq!(NEUTRAL.v900, "#0D0D0D");
        assert_eq!(NEUTRAL.v700, "#1A1A1A");
        assert_eq!(NEUTRAL.v500, "#2A2A2A");
    }

    #[test]
    fn test_figma_colors() {
        assert_eq!(FIGMA.bg, "#141415");
        assert_eq!(FIGMA.surface, "#1C1C1D");
        assert_eq!(FIGMA.elevated, "#252528");
        assert_eq!(FIGMA.border, "#2E2E31");
        assert_eq!(FIGMA.text_surface, "#FCFCFC");
    }

    #[test]
    fn test_syntax_tokens() {
        let syn = syntax();
        assert_eq!(syn.keyword, "#FEAB78");
        assert_eq!(syn.string, "#FFB7FA");
        assert_eq!(syn.number, "#8EFF96");
        assert_eq!(syn.comment, "rgba(255,255,255,0.5)");
        assert_eq!(syn.function_, "#66BFFF");
        assert_eq!(syn.red, "#FF5370");
        assert_eq!(syn.green, "#8EFF96");
    }

    #[test]
    fn test_line_heights() {
        let lh = line_heights();
        assert_eq!(lh.none, 1.0);
        assert_eq!(lh.normal, 1.5);
        assert_eq!(lh.tight, 1.2);
        assert!((lh.compact - 1.1428).abs() < 0.001);
    }

    #[test]
    fn test_master_tokens_fn() {
        let t = tokens();
        assert_eq!(t.colors.background, "#141415");
        assert_eq!(t.spacing.four, 16.0);
        assert_eq!(t.font_sizes.base, 16.0);
        assert_eq!(t.radius.md, 8.0);
        assert_eq!(t.z_indices.modal, 500);
        assert_eq!(t.durations.normal, 200);
    }
}
