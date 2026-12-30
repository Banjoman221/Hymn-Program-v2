use iced::border::Radius;
use iced::theme::Palette;
use iced::widget::{button, container, pick_list, text_input};
use iced::{Border, Color, Shadow, Theme, Vector, color};

// Calm Teal Dark-Only Palette
pub const CANVAS: Color = color!(0x0C1113);
pub const HEADER_BG: Color = color!(0x11181B);
pub const SURFACE: Color = color!(0x151D21);
pub const SURFACE_ALT: Color = color!(0x1D282E);
pub const SURFACE_HOVER: Color = color!(0x26343B);
pub const STAGE_MATTE: Color = color!(0x070A0C);
pub const BORDER: Color = color!(0x26353D);
pub const BORDER_STRONG: Color = color!(0x354A55);

pub const ACCENT: Color = color!(0x14B8A6);
pub const ACCENT_HOVER: Color = color!(0x2DD4BF);
pub const ACCENT_DARK: Color = color!(0x0F766E);
pub const ACCENT_SOFT: Color = color!(0x112E2D);
pub const ACCENT_TEXT: Color = color!(0x99F6E4);
pub const ACCENT_ON_SOLID: Color = color!(0x071A18);

pub const EMERALD: Color = color!(0x16A34A);
pub const EMERALD_HOVER: Color = color!(0x22C55E);
pub const EMERALD_SOFT: Color = color!(0x123322);

pub const CRIMSON: Color = color!(0xDC2626);
pub const CRIMSON_HOVER: Color = color!(0xEF4444);
pub const CRIMSON_SOFT: Color = color!(0x3A171D);

pub const TEXT_PRIMARY: Color = color!(0xF0F6F7);
pub const TEXT_MUTED: Color = color!(0x94A9B2);
pub const TEXT_DIM: Color = color!(0x647A84);

pub fn app_theme() -> Theme {
    Theme::custom(
        "HymnOS Calm Teal",
        Palette {
            background: CANVAS,
            text: TEXT_PRIMARY,
            primary: ACCENT,
            success: EMERALD,
            warning: color!(0xF59E0B),
            danger: CRIMSON,
        },
    )
}

pub fn header_bar(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(HEADER_BG.into()),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: Radius::new(0.0),
        },
        ..Default::default()
    }
}

pub fn logo_badge(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(ACCENT_SOFT.into()),
        border: Border {
            color: ACCENT_DARK,
            width: 1.0,
            radius: Radius::new(7.0),
        },
        ..Default::default()
    }
}

pub fn tooltip_box(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(SURFACE_ALT.into()),
        text_color: Some(TEXT_PRIMARY),
        border: Border {
            color: BORDER_STRONG,
            width: 1.0,
            radius: Radius::new(6.0),
        },
        ..Default::default()
    }
}

pub fn icon_header_btn(_theme: &Theme, status: button::Status) -> button::Style {
    let (bg, border) = match status {
        button::Status::Hovered => (ACCENT_SOFT, ACCENT),
        button::Status::Pressed => (SURFACE_HOVER, ACCENT_HOVER),
        button::Status::Disabled => (SURFACE, BORDER),
        button::Status::Active => (SURFACE_ALT, BORDER),
    };
    button::Style {
        background: Some(bg.into()),
        text_color: ACCENT_TEXT,
        border: Border {
            color: border,
            width: 1.0,
            radius: Radius::new(8.0),
        },
        ..Default::default()
    }
}

pub fn card(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(SURFACE.into()),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: Radius::new(10.0),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.30),
            offset: Vector::new(0.0, 2.0),
            blur_radius: 8.0,
        },
        ..Default::default()
    }
}

pub fn inset_list(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(CANVAS.into()),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: Radius::new(8.0),
        },
        ..Default::default()
    }
}

pub fn stage_bezel(is_live: bool) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(STAGE_MATTE.into()),
        border: Border {
            color: if is_live { CRIMSON } else { BORDER_STRONG },
            width: if is_live { 2.0 } else { 1.0 },
            radius: Radius::new(8.0),
        },
        ..Default::default()
    }
}

pub fn live_pill(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(CRIMSON_SOFT.into()),
        text_color: Some(color!(0xFCA5A5)),
        border: Border {
            color: CRIMSON,
            width: 1.0,
            radius: Radius::new(999.0),
        },
        ..Default::default()
    }
}

pub fn preview_pill(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(ACCENT_SOFT.into()),
        text_color: Some(ACCENT_TEXT),
        border: Border {
            color: ACCENT_DARK,
            width: 1.0,
            radius: Radius::new(999.0),
        },
        ..Default::default()
    }
}

pub fn muted_pill(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(SURFACE_ALT.into()),
        text_color: Some(TEXT_MUTED),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: Radius::new(999.0),
        },
        ..Default::default()
    }
}

pub fn number_badge(selected: bool) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(if selected { ACCENT } else { SURFACE_ALT }.into()),
        text_color: Some(if selected { ACCENT_ON_SOLID } else { ACCENT_TEXT }),
        border: Border {
            color: if selected { ACCENT_HOVER } else { BORDER },
            width: 1.0,
            radius: Radius::new(5.0),
        },
        ..Default::default()
    }
}

pub fn notice_banner(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(ACCENT_SOFT.into()),
        text_color: Some(ACCENT_TEXT),
        border: Border {
            color: ACCENT_DARK,
            width: 1.0,
            radius: Radius::new(8.0),
        },
        ..Default::default()
    }
}

pub fn error_banner(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(CRIMSON_SOFT.into()),
        text_color: Some(color!(0xFECACA)),
        border: Border {
            color: CRIMSON,
            width: 1.0,
            radius: Radius::new(8.0),
        },
        ..Default::default()
    }
}

pub fn primary_btn(_theme: &Theme, status: button::Status) -> button::Style {
    let (bg, text_color) = match status {
        button::Status::Hovered => (ACCENT_HOVER, ACCENT_ON_SOLID),
        button::Status::Pressed => (ACCENT_DARK, ACCENT_ON_SOLID),
        button::Status::Disabled => (SURFACE_ALT, TEXT_DIM),
        button::Status::Active => (ACCENT, ACCENT_ON_SOLID),
    };
    button::Style {
        background: Some(bg.into()),
        text_color,
        border: Border {
            color: ACCENT_HOVER,
            width: 1.0,
            radius: Radius::new(7.0),
        },
        ..Default::default()
    }
}

pub fn go_live_btn(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => EMERALD_HOVER,
        button::Status::Pressed => color!(0x15803D),
        button::Status::Disabled => SURFACE_ALT,
        button::Status::Active => EMERALD,
    };
    button::Style {
        background: Some(bg.into()),
        text_color: Color::WHITE,
        border: Border {
            color: EMERALD_HOVER,
            width: 1.0,
            radius: Radius::new(8.0),
        },
        ..Default::default()
    }
}

pub fn stop_live_btn(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => CRIMSON_HOVER,
        button::Status::Pressed => color!(0xB91C1C),
        button::Status::Disabled => SURFACE_ALT,
        button::Status::Active => CRIMSON,
    };
    button::Style {
        background: Some(bg.into()),
        text_color: Color::WHITE,
        border: Border {
            color: CRIMSON_HOVER,
            width: 1.0,
            radius: Radius::new(8.0),
        },
        ..Default::default()
    }
}

pub fn secondary_btn(_theme: &Theme, status: button::Status) -> button::Style {
    let (bg, border) = match status {
        button::Status::Hovered => (SURFACE_HOVER, BORDER_STRONG),
        button::Status::Pressed => (SURFACE, BORDER),
        button::Status::Disabled => (SURFACE, BORDER),
        button::Status::Active => (SURFACE_ALT, BORDER),
    };
    let text_color = if matches!(status, button::Status::Disabled) {
        TEXT_DIM
    } else {
        TEXT_PRIMARY
    };
    button::Style {
        background: Some(bg.into()),
        text_color,
        border: Border {
            color: border,
            width: 1.0,
            radius: Radius::new(7.0),
        },
        ..Default::default()
    }
}

pub fn ghost_btn(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Some(SURFACE_ALT.into()),
        button::Status::Pressed => Some(SURFACE_HOVER.into()),
        _ => None,
    };
    let text_color = match status {
        button::Status::Hovered | button::Status::Pressed => TEXT_PRIMARY,
        button::Status::Disabled => TEXT_DIM,
        button::Status::Active => TEXT_MUTED,
    };
    button::Style {
        background: bg,
        text_color,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: Radius::new(6.0),
        },
        ..Default::default()
    }
}

pub fn list_row_btn(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (bg, border) = if selected {
            (ACCENT_SOFT, ACCENT_DARK)
        } else {
            match status {
                button::Status::Hovered => (SURFACE_ALT, BORDER),
                button::Status::Pressed => (SURFACE_HOVER, BORDER_STRONG),
                _ => (Color::TRANSPARENT, Color::TRANSPARENT),
            }
        };
        button::Style {
            background: Some(bg.into()),
            text_color: TEXT_PRIMARY,
            border: Border {
                color: border,
                width: 1.0,
                radius: Radius::new(6.0),
            },
            ..Default::default()
        }
    }
}

pub fn queue_row_btn(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (bg, border) = if active {
            (EMERALD_SOFT, EMERALD)
        } else {
            match status {
                button::Status::Hovered => (SURFACE_HOVER, BORDER_STRONG),
                button::Status::Pressed => (SURFACE_ALT, BORDER),
                _ => (SURFACE_ALT, BORDER),
            }
        };
        button::Style {
            background: Some(bg.into()),
            text_color: TEXT_PRIMARY,
            border: Border {
                color: border,
                width: 1.0,
                radius: Radius::new(6.0),
            },
            ..Default::default()
        }
    }
}

pub fn inline_add_btn(_theme: &Theme, status: button::Status) -> button::Style {
    let (bg, text_color, border) = match status {
        button::Status::Hovered => (ACCENT, ACCENT_ON_SOLID, ACCENT_HOVER),
        button::Status::Pressed => (ACCENT_DARK, ACCENT_ON_SOLID, ACCENT),
        _ => (SURFACE_ALT, ACCENT_TEXT, BORDER),
    };
    button::Style {
        background: Some(bg.into()),
        text_color,
        border: Border {
            color: border,
            width: 1.0,
            radius: Radius::new(5.0),
        },
        ..Default::default()
    }
}

pub fn danger_ghost_btn(_theme: &Theme, status: button::Status) -> button::Style {
    let (bg, text_color) = match status {
        button::Status::Hovered => (Some(CRIMSON_SOFT.into()), color!(0xFCA5A5)),
        button::Status::Pressed => (Some(CRIMSON.into()), Color::WHITE),
        _ => (None, TEXT_DIM),
    };
    button::Style {
        background: bg,
        text_color,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: Radius::new(5.0),
        },
        ..Default::default()
    }
}

pub fn search_input(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let border_color = match status {
        text_input::Status::Focused { .. } => ACCENT,
        text_input::Status::Hovered => BORDER_STRONG,
        _ => BORDER,
    };
    text_input::Style {
        background: CANVAS.into(),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: Radius::new(8.0),
        },
        icon: TEXT_MUTED,
        placeholder: TEXT_DIM,
        value: TEXT_PRIMARY,
        selection: ACCENT_SOFT,
    }
}

pub fn dark_pick_list(_theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    let border_color = match status {
        pick_list::Status::Opened { .. } => ACCENT,
        pick_list::Status::Hovered => BORDER_STRONG,
        pick_list::Status::Active => BORDER,
    };
    pick_list::Style {
        text_color: TEXT_PRIMARY,
        placeholder_color: TEXT_DIM,
        handle_color: TEXT_MUTED,
        background: CANVAS.into(),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: Radius::new(7.0),
        },
    }
}
