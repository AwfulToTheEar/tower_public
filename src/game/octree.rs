use crate::game::{DespawnNextTick, despawn_next_tick, GameplaySystems};
use bevy::color::palettes;
use bevy::prelude::*;
use oktree::prelude::*;
use crate::PausableSystems;

pub fn plugin(app: &mut App) {
    app.configure_sets(Update, OctreeSystems)
        .add_systems(
            Update,
            (
                (
                    remove_tree_elements.before(despawn_next_tick),
                    add_or_update_tree_elements.after(despawn_next_tick),
                )
                    .chain(),
                //draw_nodes,
                //draw_elements,
            )
                .in_set(GameplaySystems)
                .in_set(PausableSystems)
                .in_set(OctreeSystems),
        );
}

#[derive(SystemSet, Clone, Eq, PartialEq, Hash, Debug)]
pub struct OctreeSystems;

#[derive(Component)]
pub struct Tree {
    detail: u32,
    data: Octree<u32, OctreeElement<u32>>,
}

impl Tree {
    pub(crate) fn new(half_size: u32, detail: Option<u32>) -> Self {
        let detail = detail.unwrap_or(1);
        let half_size = half_size * detail;

        let data = Octree::<u32, _>::from_aabb(
            Aabb::<u32>::new(TUVec3::splat(half_size), half_size).unwrap(),
        );

        Self { detail, data }
    }

    pub(crate) fn data(&self) -> &Octree<u32, OctreeElement<u32>> {
        &self.data
    }

    pub(crate) fn detail(&self) -> u32 {
        self.detail
    }
}

#[derive(Component, Default, Clone)]
pub struct TreeElement {
    pub id: Option<ElementId>,
}

pub struct OctreeElement<U: Unsigned> {
    pub entity: Entity,
    aabb: Aabb<U>,
}

impl<U: Unsigned> Volume for OctreeElement<U> {
    type U = U;

    fn volume(&self) -> Aabb<Self::U> {
        self.aabb
    }
}

fn add_or_update_tree_elements(
    mut s_tree: Single<(&GlobalTransform, &mut Tree)>,
    mut q_elements: Populated<
        (Entity, &GlobalTransform, &mut TreeElement),
        Or<(Changed<GlobalTransform>, Changed<TreeElement>)>,
    >,
) {
    let (tree_transform, mut tree) = s_tree.into_inner();

    for (entity, transform, mut element) in q_elements.iter_mut() {
        let pos = ((transform.translation() - tree_transform.translation()) * tree.detail() as f32)
            .as_uvec3();
        let aabb = TUVec3::<u32>::new(pos.x, pos.y, pos.z).unit_aabb();

        if let Some(id) = element.id {
            let _ = tree.data.remove(id);
        };

        let Ok(id) = tree.data.insert(OctreeElement::<u32> { entity, aabb }) else {
            continue;
        };

        element.id = Some(id);
    }
}

fn remove_tree_elements(
    mut s_tree: Single<&mut Tree>,
    q_elements_to_be_removed: Query<&TreeElement, With<DespawnNextTick>>,
) {
    for id in q_elements_to_be_removed
        .iter()
        .flat_map(|element| element.id)
    {
        let _ = s_tree.data.remove(id);
    }
}

fn draw_nodes(mut gizmos: Gizmos, s_tree: Single<(&GlobalTransform, &mut Tree)>, transform_helper: TransformHelper) {
    let (tree_transform, tree) = s_tree.into_inner();

    for node in tree.data().iter_nodes() {
        let scale = node.aabb.size() as f32;
        let transform = Transform::from_translation(
            Vec3::from(node.aabb.center() / tree.detail()) + tree_transform.translation(),
        )
        .with_scale(Vec3::splat(scale / tree.detail() as f32));

        match node.ntype {
            NodeType::Empty => gizmos.cube(transform, Color::srgb(0.7, 0.7, 0.7)),
            NodeType::Leaf(_) => gizmos.cube(transform, Color::srgb(0.9, 0.45, 0.0)),
            NodeType::Branch(_) => (),
        };
    }
}

fn draw_elements(mut gizmos: Gizmos, s_tree: Single<(&GlobalTransform, &mut Tree)>, transform_helper: TransformHelper) {
    let (tree_transform, tree) = s_tree.into_inner();

    for element in tree.data().iter() {
        let t: Vec3A = (Vec3::from(element.volume().center() / tree.detail())
            + tree_transform.translation())
        .into();

        gizmos.sphere(
            Isometry3d::from_translation(t),
            (element.volume().size() / tree.detail()) as f32,
            palettes::tailwind::GREEN_500,
        );
    }
}
