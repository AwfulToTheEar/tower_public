use crate::general_controls::SelectType;
use crate::general_controls::{MultiSelect2D, MultiSelect3D, SelectCell};
use bevy::math::bounding::Aabb3d;
use bevy::prelude::*;
use bevy_enhanced_input::prelude::*;
use enum_iterator::Sequence;
use std::marker::PhantomData;

pub fn plugin_general(app: &mut App) {
    app.add_sub_state::<MultiSelectType>()
        .add_observer(start_3d)
        .add_observer(complete_3d);
}
pub fn plugin<M: Send + Sync + 'static + Unpin + Default>(app: &mut App) {
    app.add_input_context::<MultiSelect<M>>()
        .add_observer(on_select_area::<M>)
        .add_observer(add_multi_select::<M>)
        .add_observer(remove_multi_select::<M>)
        .add_systems(
            OnEnter(MultiSelectType::Multi2D),
            enter_multi_select_2d::<M>,
        )
        .add_systems(
            OnEnter(MultiSelectType::Multi3D),
            enter_multi_select_3d::<M>,
        )
        .add_systems(Update, mark_multi_select_bounds::<M>);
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
    MultiSelect2D<M>,
    MultiSelect3D<M>,
    ContextActivity::<MultiSelect3D<M>>::INACTIVE,
)]
pub struct MultiSelect<M: Send + Sync + 'static + Default>(PhantomData<M>);

#[derive(Component, Default, Clone)]
pub struct MultiSelectStartCell<M>(PhantomData<M>);

#[derive(Component, Default, Clone)]
pub struct MultiSelectBetweenCell<M>(PhantomData<M>);

#[derive(Component, Default, Clone)]
pub struct MultiSelectEndCell<M>(PhantomData<M>);

fn add_multi_select<M: Send + Sync + 'static + Unpin + Default>(
    event: On<Add, MultiSelect<M>>,
    mut commands: Commands,
) {
    commands.entity(event.entity).insert(actions!(
        MultiSelect<M>[
            (Action::<Toggle3D>::new(), bindings!(KeyCode::ControlRight, KeyCode::ControlLeft)),
        ]
    ));
}

fn remove_multi_select<M: Send + Sync + 'static + Default>(
    event: On<Remove, MultiSelect<M>>,
    mut commands: Commands,
) {
    commands
        .entity(event.entity)
        .despawn_related::<Actions<MultiSelect<M>>>();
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

fn enter_multi_select_3d<M: Send + Sync + 'static + Default>(
    s_select_mode: Single<Entity, With<MultiSelect<M>>>,
    mut commands: Commands,
) {
    commands.entity(*s_select_mode).insert((
        ContextActivity::<MultiSelect3D<M>>::ACTIVE,
        ContextActivity::<MultiSelect2D<M>>::INACTIVE,
    ));
}

fn enter_multi_select_2d<M: Send + Sync + 'static + Default>(
    s_select_mode: Single<Entity, With<MultiSelect<M>>>,
    mut commands: Commands,
) {
    commands.entity(*s_select_mode).insert((
        ContextActivity::<MultiSelect3D<M>>::INACTIVE,
        ContextActivity::<MultiSelect2D<M>>::ACTIVE,
    ));
}

fn mark_multi_select_bounds<M: Send + Sync + 'static>(
    s_start: Single<&Transform, With<MultiSelectStartCell<M>>>,
    s_between: Option<Single<&Transform, With<MultiSelectBetweenCell<M>>>>,
    s_end: Option<Single<&Transform, With<MultiSelectEndCell<M>>>>,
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

fn on_select_area<M: Send + Sync + 'static>(event: On<SelectArea>, mut commands: Commands) {
    let SelectArea { start, end } = *event;

    for x in end.x.min(start.x)..=end.x.max(start.x) {
        for y in end.y.min(start.y)..=end.y.max(start.y) {
            for z in end.z.min(start.z)..=end.z.max(start.z) {
                let vec = IVec3::new(x, y, z);

                commands.trigger(SelectCell::<M>::from(vec))
            }
        }
    }
}
