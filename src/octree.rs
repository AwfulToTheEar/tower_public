use crate::game::{DespawnNextTick, despawn_next_tick};
use bevy::color::palettes;
use bevy::prelude::*;
use oktree::prelude::*;

pub fn plugin(app: &mut App) {
    app.configure_sets(Update, OctreeSystems.run_if(resource_exists::<Tree>))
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
                .in_set(OctreeSystems),
        );
}

#[derive(SystemSet, Clone, Eq, PartialEq, Hash, Debug)]
pub struct OctreeSystems;

#[derive(Resource)]
pub struct Tree {
    pub root: Entity,
    detail: u32,
    data: Octree<u32, OctreeElement<u32>>,
}

impl Tree {
    pub(crate) fn new(root: Entity, half_size: u32, detail: Option<u32>) -> Self {
        let detail = detail.unwrap_or(1);
        let half_size = half_size * detail;

        let data = Octree::<u32, _>::from_aabb(
            Aabb::<u32>::new(TUVec3::splat(half_size), half_size).unwrap(),
        );

        Self { root, detail, data }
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
    mut tree: ResMut<Tree>,
    mut q_elements: Populated<
        (Entity, &GlobalTransform, &mut TreeElement),
        Or<(Changed<GlobalTransform>, Changed<TreeElement>)>,
    >,
    transform_helper: TransformHelper,
) {
    let Ok(tree_root_pos) = transform_helper.compute_global_transform(tree.root) else {
        return;
    };

    for (entity, transform, mut element) in q_elements.iter_mut() {
        let pos = ((transform.translation() - tree_root_pos.translation()) * tree.detail() as f32)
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
    mut tree: ResMut<Tree>,
    q_elements_to_be_removed: Query<&TreeElement, With<DespawnNextTick>>,
) {
    for id in q_elements_to_be_removed
        .iter()
        .flat_map(|element| element.id)
    {
        let _ = tree.data.remove(id);
    }
}

fn draw_nodes(mut gizmos: Gizmos, tree: Res<Tree>, transform_helper: TransformHelper) {
    let Ok(tree_root_pos) = transform_helper.compute_global_transform(tree.root) else {
        return;
    };

    for node in tree.data().iter_nodes() {
        let scale = node.aabb.size() as f32;
        let transform = Transform::from_translation(
            Vec3::from(node.aabb.center() / tree.detail()) + tree_root_pos.translation(),
        )
        .with_scale(Vec3::splat(scale / tree.detail() as f32));

        match node.ntype {
            NodeType::Empty => gizmos.cube(transform, Color::srgb(0.7, 0.7, 0.7)),
            NodeType::Leaf(_) => gizmos.cube(transform, Color::srgb(0.9, 0.45, 0.0)),
            NodeType::Branch(_) => (),
        };
    }
}

fn draw_elements(mut gizmos: Gizmos, tree: Res<Tree>, transform_helper: TransformHelper) {
    let Ok(tree_root_pos) = transform_helper.compute_global_transform(tree.root) else {
        return;
    };

    for element in tree.data().iter() {
        let t: Vec3A = (Vec3::from(element.volume().center() / tree.detail())
            + tree_root_pos.translation())
        .into();

        gizmos.sphere(
            Isometry3d::from_translation(t),
            (element.volume().size() / tree.detail()) as f32,
            palettes::tailwind::GREEN_500,
        );
    }
}
