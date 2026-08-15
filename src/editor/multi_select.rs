use crate::general_controls::{SelectCell, SelectType};
use crate::multi_select_2d::MultiSelect2D;
use crate::multi_select_3d::MultiSelect3D;
use bevy::math::bounding::Aabb3d;
use bevy::prelude::*;
use bevy_enhanced_input::prelude::*;
use enum_iterator::Sequence;
use crate::module::Cell;
use crate::select_mode::Selected;

pub fn plugin(app: &mut App) {
    app.add_input_context::<MultiSelect>()
        .add_sub_state::<MultiSelectType>()
        .add_observer(add_multi_select)
        .add_observer(remove_multi_select)
        .add_observer(start_3d)
        .add_observer(complete_3d)
        .add_observer(on_select_area)
        .add_systems(OnEnter(MultiSelectType::Multi2D), enter_multi_select_2d)
        .add_systems(OnEnter(MultiSelectType::Multi3D), enter_multi_select_3d)
        .add_systems(Update, mark_multi_select_bounds);
}

#[derive(InputAction)]
#[action_output(bool)]
struct Toggle3D;

#[derive(Event)]
pub struct SelectArea {
    pub start: IVec3,
    pub end: IVec3,
}

#[derive(SubStates, Eq, PartialEq, Clone, Copy, Hash, Debug, Default, Sequence)]
#[source(SelectType = SelectType::Multi)]
pub enum MultiSelectType {
    #[default]
    Multi2D,
    Multi3D,
}

#[derive(Component, Default, Clone)]
#[require(
    MultiSelect2D,
    MultiSelect3D,
    ContextActivity::<MultiSelect3D>::INACTIVE,
)]
pub struct MultiSelect;

#[derive(Component, Default, Clone)]
pub struct MultiSelectStartCell;

#[derive(Component, Default, Clone)]
pub struct MultiSelectBetweenCell;

#[derive(Component, Default, Clone)]
pub struct MultiSelectEndCell;

fn add_multi_select(event: On<Add, MultiSelect>, mut commands: Commands) {
    commands.entity(event.entity).insert(actions!(
        MultiSelect[
            (Action::<Toggle3D>::new(), bindings!(KeyCode::ControlRight, KeyCode::ControlLeft)),
        ]
    ));
}

fn remove_multi_select(event: On<Remove, MultiSelect>, mut commands: Commands) {
    commands
        .entity(event.entity)
        .despawn_related::<Actions<MultiSelect>>();
}

fn start_3d(_: On<Start<Toggle3D>>, mut next_select_type: ResMut<NextState<MultiSelectType>>) {
    next_select_type.set(MultiSelectType::Multi3D);
}

fn complete_3d(
    _: On<Complete<Toggle3D>>,
    mut next_select_type: ResMut<NextState<MultiSelectType>>,
) {
    next_select_type.set(MultiSelectType::Multi2D);
}

fn enter_multi_select_3d(s_select_mode: Single<Entity, With<MultiSelect>>, mut commands: Commands) {
    commands.entity(*s_select_mode).insert((
        ContextActivity::<MultiSelect3D>::ACTIVE,
        ContextActivity::<MultiSelect2D>::INACTIVE,
    ));
}

fn enter_multi_select_2d(s_select_mode: Single<Entity, With<MultiSelect>>, mut commands: Commands) {
    commands.entity(*s_select_mode).insert((
        ContextActivity::<MultiSelect3D>::INACTIVE,
        ContextActivity::<MultiSelect2D>::ACTIVE,
    ));
}

fn mark_multi_select_bounds(
    s_start: Single<&Transform, With<MultiSelectStartCell>>,
    s_between: Option<Single<&Transform, With<MultiSelectBetweenCell>>>,
    s_end: Option<Single<&Transform, With<MultiSelectEndCell>>>,
    mut gizmos: Gizmos,
) {
    let start = s_start.translation;
    let end = s_end.map(|end| end.translation).unwrap_or(
        s_between
            .map(|between| between.translation)
            .unwrap_or(s_start.translation),
    );
    let between = end - start;

    gizmos.aabb_3d(
        Aabb3d::new(between / 2., (between.abs() + Vec3::ONE) / 2.),
        Transform::from_translation(start + Vec3::ONE / 2.),
        Color::BLACK,
    )
}

fn on_select_area(event: On<SelectArea>, mut commands: Commands) {
    let SelectArea { start, end } = *event;

    info!("Selecting area from {} to {}", start, end);

    for x in end.x.min(start.x)..=end.x.max(start.x) {
        for y in end.y.min(start.y)..=end.y.max(start.y) {
            for z in end.z.min(start.z)..=end.z.max(start.z) {
                let vec = IVec3::new(x, y, z);

                commands.trigger(SelectCell(vec))
            }
        }
    }
}
