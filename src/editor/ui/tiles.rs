use crate::ui::camera_view::CameraView;
use crate::ui::file_settings::FileSettings;
use crate::ui::inspector::Inspector;
use crate::ui::module_settings::ModuleSettings;
use bevy::ecs::resource::IsResource;
use bevy::ecs::system::{RunSystemError, RunSystemOnce};
use bevy::prelude::*;
use bevy::settings::{ReflectSettingsGroup, SettingsGroup};
use bevy_inspector_egui::egui::{Ui, WidgetText};
use egui_tiles::{Container, Linear, LinearDir, SimplificationOptions, TileId, Tree, UiResponse};
use polymorphic_enum::polymorphic_enum;

pub fn plugin(app: &mut App) {
    app.init_resource::<EguiPointer>()
        .init_resource::<EguiTree>()
        .add_systems(Startup, load_egui_tree_serialized)
        .add_systems(Update, sync_egui_tree_serialized);
}

#[derive(Resource, Default, Debug)]
pub struct EguiPointer {
    pub delta: Vec2,
    pub position: Vec2,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Pane {
    pub name: String,
    pub pane_type: PaneType,
}

pub(crate) fn build_pane_ui<'a, M, T: IntoSystem<(InMut<'a, Ui>, InMut<'a, Pane>), (), M>>(
    system: T,
    world: &mut World,
    ui: &mut Ui,
    pane: &mut Pane,
) -> Result<(), RunSystemError> {
    world.run_system_once_with(system, (ui, pane))
}

polymorphic_enum!(
    pub trait PaneBuilder {
        fn setup_pane(
            &self,
            world: &mut World,
            ui: &mut Ui,
            pane: &mut Pane,
        ) -> Result<(), RunSystemError>;
    }

    use CameraView;
    use ModuleSettings;
    use Inspector;
    use FileSettings;

    #[derive(Clone, serde::Serialize, serde::Deserialize)]
    pub enum PaneType {
        CameraView { pub cursor_last: Option<Vec2> },
        ModuleSettings,
        Inspector,
        FileSettings,
    }
);

#[derive(Resource, SettingsGroup, Reflect, Default)]
#[reflect(Resource, SettingsGroup, Default)]
pub struct EguiTreeSerialized(String);

#[derive(Resource, serde::Serialize, serde::Deserialize)]
pub struct EguiTree(pub Tree<Pane>);

impl FromWorld for EguiTree {
    fn from_world(world: &mut World) -> Self {
        let camera_view_pane = Pane {
            name: "Camera View".to_string(),
            pane_type: CameraView { cursor_last: None }.into(),
        };

        let module_settings_pane = Pane {
            name: "Module Settings".to_string(),
            pane_type: ModuleSettings.into(),
        };

        let inspector_pane = Pane {
            name: "Inspector".to_string(),
            pane_type: Inspector.into(),
        };

        let file_settings_pane = Pane {
            name: "File Settings".to_string(),
            pane_type: FileSettings.into(),
        };

        let mut tiles = egui_tiles::Tiles::default();

        let module_settings = tiles.insert_pane(module_settings_pane);

        let inspector = tiles.insert_pane(inspector_pane);

        let sidebar_left = tiles.insert_tab_tile(vec![module_settings, inspector]);

        let main = tiles.insert_pane(camera_view_pane);

        let sidebar_right = tiles.insert_pane(file_settings_pane);

        let mut root_container = Linear::new(
            LinearDir::Horizontal,
            vec![sidebar_left, main, sidebar_right],
        );

        root_container.shares.set_share(main, 3.);

        let root = tiles.insert_container(Container::Linear(root_container));

        let tree = egui_tiles::Tree::new("my_tree", root, tiles);

        Self(tree)
    }
}

pub struct TreeBehaviour<'a>(pub &'a mut World);

impl<'a> egui_tiles::Behavior<Pane> for TreeBehaviour<'a> {
    fn tab_title_for_pane(&mut self, pane: &Pane) -> WidgetText {
        pane.name.clone().into()
    }

    fn pane_ui(&mut self, ui: &mut Ui, tile_id: TileId, pane: &mut Pane) -> UiResponse {
        let _ = pane.pane_type.clone().setup_pane(self.0, ui, pane);

        egui_tiles::UiResponse::None
    }

    fn simplification_options(&self) -> SimplificationOptions {
        SimplificationOptions {
            all_panes_must_have_tabs: true,
            ..default()
        }
    }
}

fn load_egui_tree_serialized(
    egui_tree_serialized: Res<EguiTreeSerialized>,
    mut egui_tree: ResMut<EguiTree>,
) -> Result {
    info!("Loading egui tree from {}", egui_tree_serialized.0);

    *egui_tree = ron::from_str(egui_tree_serialized.0.as_str())?;

    Ok(())
}

fn sync_egui_tree_serialized(
    mut egui_tree_serialized: ResMut<EguiTreeSerialized>,
    egui_tree: Res<EguiTree>,
    time: Res<Time>,
    mut throttle: Local<Option<Timer>>,
) -> Result {
    let throttle = throttle.get_or_insert(Timer::from_seconds(1., TimerMode::Repeating));

    throttle.tick(time.delta());

    if !throttle.just_finished() {
        return Ok(());
    }

    egui_tree_serialized.0 = ron::to_string(&*egui_tree)?;

    Ok(())
}
