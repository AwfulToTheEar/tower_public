use crate::{menus::Menu, theme::prelude::*};
use bevy::{input::common_conditions::input_just_pressed, prelude::*};
use crate::menus::MenuUi;
use crate::screens::Screen;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Menu::Controls), spawn_credits_menu);
    app.add_systems(
        Update,
        go_back.run_if(in_state(Menu::Controls).and_then(input_just_pressed(KeyCode::Escape))),
    );
}

fn spawn_credits_menu(mut commands: Commands) {
    commands.spawn_scene(bsn! {
        @widget::ui_root("Controls Menu")
        MenuUi
        GlobalZIndex(2)
        DespawnOnExit<Menu>(Menu::Controls)
        Children [
            @widget::header("Controls")
            --
            @controls()
            --
            @widget::button("Back")
            on(go_back_on_click)
        ]
    });
}

fn controls() -> impl Scene {
    grid(vec![
        ["Spin Camera Left:", "Q"],
        ["Spin Camera Right:", "E"],
        ["Move Forward:", "W"],
        ["Move Left:", "A"],
        ["Move Backwards:", "S"],
        ["Move Right:", "D"],
        ["Dash:", "Shift"],
        ["Shoot:", "Left Click"],
        ["Spawn Enemy On Cursor:", "Right Click"],
    ])
}

fn grid(content: Vec<[&'static str; 2]>) -> impl Scene {
    let children: Vec<_> = content
        .into_iter()
        .flatten()
        .enumerate()
        .map(|(i, text)| {
            bsn! {
                @widget::label(text)
                Node {
                    justify_self: {if i.is_multiple_of(2) {
                        JustifySelf::End
                    } else {
                        JustifySelf::Start
                    }}
                }
            }
        })
        .collect();
    bsn! {
        Name("Grid")
        Node {
            display: Display::Grid,
            row_gap: px(10),
            column_gap: px(30),
            grid_template_columns: {vec![RepeatedGridTrack::px(2, 400.0)]}
        }
        Children [
            {children}
        ]
    }
}

fn go_back_on_click(_: On<PointerClick>, mut next_menu: ResMut<NextState<Menu>>) {
    next_menu.set(Menu::Main);
}

fn go_back(mut next_menu: ResMut<NextState<Menu>>, screen: Res<State<Screen>>) {
    if screen.get() == &Screen::Gameplay {
        next_menu.set(Menu::Pause);
        return;
    }

    next_menu.set(Menu::Main);
}