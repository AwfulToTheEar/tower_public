//! Helper functions for creating common widgets.


use bevy::prelude::*;
use bevy::ui_widgets::Button;
use bevy::text::FontSourceTemplate;
use bevy::ui_render::stack_z_offsets::TEXT;
use crate::theme::{interaction::InteractionPalette, palette::*};

/// A root UI node that fills the window and centers its content.
pub fn ui_root(name: impl Into<String>) -> impl Scene {
    bsn! {
        Name({name.into()})
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            flex_direction: FlexDirection::Column,
            row_gap: px(20),
        }
        Pickable::IGNORE
    }
}

pub fn ui_text(text: impl Into<String>, font_size: impl Into<FontSize>, color: impl Into<Color>) -> impl Scene {
    bsn! {
        Name("Text")
        Text(text)
        TextFont {
            font: FontSourceTemplate::Handle("fonts/BlackOpsOne-Regular.ttf"),
            font_size: font_size,
        }
        TextColor(color)
    }
}

/// A simple header label. Bigger than [`label`].
pub fn header(text: impl Into<String>) -> impl Scene {
    bsn! {
        Name("Header")
        @ui_text(text, px(40.), HEADER_TEXT)
    }
}

/// A simple text label.
pub fn label(text: impl Into<String>) -> impl Scene {
    bsn! {
        Name("Label")
        @ui_text(text, px(24.), LABEL_TEXT)
    }
}

/// A large rounded button with text and an action defined as an [`Observer`].
pub fn button(text: impl Into<String>) -> impl Scene
{
    bsn! {
        @button_base(text)
        Node {
            width: px(380),
            height: px(80),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::MAX,
        }
    }
}

/// A small square button with text and an action defined as an [`Observer`].
pub fn button_small(text: impl Into<String>) -> impl Scene
{
    bsn! {
        @button_base(text)
        Node {
            width: px(30),
            height: px(30),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
        }
    }
}

/// A simple button with text and an action defined as an [`Observer`]. The button's layout is provided by `button_bundle`.
fn button_base(text: impl Into<String>) -> impl Scene
{
    let text = text.into();
    bsn! {
        Name("Button")
        Button
        BackgroundColor(BUTTON_BACKGROUND)
        InteractionPalette {
            none: BUTTON_BACKGROUND,
            hovered: BUTTON_HOVERED_BACKGROUND,
            pressed: BUTTON_PRESSED_BACKGROUND,
        }
        Children [
            Name("Button Text")
            @ui_text(text, px(40.), BUTTON_TEXT)
            Pickable::IGNORE
        ]
    }
}
