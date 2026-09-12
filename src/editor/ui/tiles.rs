use crate::ui::camera_view::CameraView;
use crate::ui::file_settings::FileSettings;
use crate::ui::input_selection::InputSelection;
use crate::ui::inspector::Inspector;
use crate::ui::module_settings::ModuleSettings;
use crate::ui::wfc_output_view::WFCOutputView;
use bevy::ecs::resource::IsResource;
use bevy::ecs::system::{RunSystemError, RunSystemOnce};
use bevy::picking::pointer::{PointerAction, PointerId, PointerInput};
use bevy::prelude::*;
use bevy::settings::{ReflectSettingsGroup, SettingsGroup};
use bevy_inspector_egui::egui::{Ui, WidgetText};
use egui_tiles::{Container, Linear, LinearDir, SimplificationOptions, TileId, Tree, UiResponse};
use polymorphic_enum::*;
use std::marker::PhantomData;

pub fn plugin(app: &mut App) {
    app.init_resource::<EguiTree>()
        .add_systems(Startup, load_egui_tree_serialized)
        .add_systems(Update, sync_egui_tree_serialized);
}

pub trait WithPointerId {
    const POINTER_ID: PointerId;
}

#[derive(Resource, Default, Debug)]
pub struct EguiPointer<M> {
    phantom_data: PhantomData<M>,
    pub delta: Vec2,
    pub position: Vec2,
}

impl<M> EguiPointer<M> {
    pub fn new(delta: Vec2, position: Vec2) -> Self {
        Self {
            delta,
            position,
            phantom_data: PhantomData,
        }
    }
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
    use InputSelection;
    use WFCOutputView;

    #[derive(Clone, serde::Serialize, serde::Deserialize)]
    pub enum PaneType {
        CameraView { pub cursor_last: Option<Vec2> },
        WFCOutputView { pub cursor_last: Option<Vec2> },
        ModuleSettings,
        Inspector,
        FileSettings { pub file_path: String },
        InputSelection,
    }
);

#[derive(Resource, SettingsGroup, Reflect, Default, Deref, DerefMut)]
#[reflect(Resource, SettingsGroup, Default)]
pub struct EguiTreeSerialized(String);

#[derive(Resource, serde::Serialize, serde::Deserialize, Deref, DerefMut)]
pub struct EguiTree(pub Tree<Pane>);

impl FromWorld for EguiTree {
    fn from_world(world: &mut World) -> Self {
        let mut tiles = egui_tiles::Tiles::default();

        let camera_view_pane = Pane {
            name: "Camera View".to_string(),
            pane_type: CameraView::default().into(),
        };

        let camera_view = tiles.insert_pane(camera_view_pane);

        let wfc_output_view_pane = Pane {
            name: "WFC Output View".to_string(),
            pane_type: WFCOutputView::default().into(),
        };

        let wfc_output_view = tiles.insert_pane(wfc_output_view_pane);
        
        let views_tab = tiles.insert_tab_tile(vec![camera_view, wfc_output_view]);

        let module_settings_pane = Pane {
            name: "Module Settings".to_string(),
            pane_type: ModuleSettings.into(),
        };

        let module_settings = tiles.insert_pane(module_settings_pane);

        let inspector_pane = Pane {
            name: "Inspector".to_string(),
            pane_type: Inspector.into(),
        };

        let inspector = tiles.insert_pane(inspector_pane);

        let file_settings_pane = Pane {
            name: "File Settings".to_string(),
            pane_type: FileSettings::default().into(),
        };

        let file_settings = tiles.insert_pane(file_settings_pane);
        let file_settings_tab = tiles.insert_tab_tile(vec![file_settings]);

        let input_selection_pane = Pane {
            name: "Input Selection".to_string(),
            pane_type: InputSelection.into(),
        };

        let input_selection = tiles.insert_pane(input_selection_pane);
        let input_selection_tab = tiles.insert_tab_tile(vec![input_selection]);

        let sidebar_left = tiles.insert_tab_tile(vec![module_settings, inspector]);

        let main = tiles.insert_vertical_tile(vec![views_tab, input_selection_tab]);

        let mut root_container = Linear::new(
            LinearDir::Horizontal,
            vec![sidebar_left, main, file_settings_tab],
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
        let res = pane.pane_type.clone().setup_pane(self.0, ui, pane);

        egui_tiles::UiResponse::None
    }

    fn simplification_options(&self) -> SimplificationOptions {
        SimplificationOptions {
            prune_single_child_tabs: false,
            ..default()
        }
    }
}

fn load_egui_tree_serialized(
    mut egui_tree_serialized: ResMut<EguiTreeSerialized>,
    mut egui_tree: ResMut<EguiTree>,
) {
    if egui_tree_serialized.0.is_empty() {
        return;
    }

    let Ok(new_egui_tree) = ron::from_str(egui_tree_serialized.as_str()) else {
        egui_tree_serialized.0 = "".into();
        return;
    };

    *egui_tree = new_egui_tree;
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

    **egui_tree_serialized = ron::to_string(&*egui_tree)?;

    Ok(())
}

pub fn update_pointer<M: WithPointerId + Sync + Send + 'static>(
    mut egui_pointer: ResMut<EguiPointer<M>>,
    mut inputs: MessageReader<PointerInput>,
) {
    egui_pointer.delta = Vec2::ZERO;

    let Some((delta, position)) = inputs
        .read()
        .flat_map(|movement| {
            if movement.pointer_id != M::POINTER_ID {
                return None;
            }

            let PointerAction::Move { delta } = movement.action else {
                return None;
            };

            Some((delta, movement.location.position))
        })
        .reduce(|acc, (delta, position)| (acc.0 + delta, position))
    else {
        return;
    };

    *egui_pointer = EguiPointer::<M>::new(delta, position);
}
