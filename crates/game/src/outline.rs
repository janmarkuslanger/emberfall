//! Marks what the interaction key would act on right now.

use std::collections::HashMap;

use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::actor::animate;
use crate::art::{Art, Canvas};
use crate::folk::Prompt;
use crate::{Play, Scene};

/// Just in front of what it surrounds, and behind whatever stands further south.
const IN_FRONT: f32 = 0.0001;
/// Size of the ring at the foot of a door, which has no picture of its own.
const DOORSTEP: Vec2 = Vec2::new(22.0, 10.0);

#[derive(Component)]
struct Outline;

/// Outlines drawn so far, by the picture that they surround.
#[derive(Resource, Default)]
struct Outlines(HashMap<AssetId<Image>, Handle<Image>>);

pub fn plugin(app: &mut App) {
    app.init_resource::<Outlines>()
        .add_systems(OnEnter(Scene::World), spawn)
        .add_systems(Update, show.after(animate).in_set(Play::Present));
}

fn spawn(mut commands: Commands) {
    commands.spawn((
        DespawnOnExit(Scene::World),
        Outline,
        Sprite::default(),
        Anchor::CENTER,
        Transform::default(),
        Visibility::Hidden,
    ));
}

fn show(
    prompt: Res<Prompt>,
    art: Res<Art>,
    mut images: ResMut<Assets<Image>>,
    mut outlines: ResMut<Outlines>,
    things: Query<(&GlobalTransform, Option<(&Sprite, &Anchor)>), Without<Outline>>,
    outline: Single<(&mut Sprite, &mut Anchor, &mut Transform, &mut Visibility), With<Outline>>,
) {
    let (mut sprite, mut anchor, mut transform, mut visibility) = outline.into_inner();
    let marked = prompt
        .0
        .as_ref()
        .and_then(|offer| things.get(offer.thing).ok());
    let Some((place, picture)) = marked else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    let (image, flip_x, size, around) = match picture {
        Some((thing, around)) => {
            let known = outlines.0.get(&thing.image.id()).cloned();
            let image = known.or_else(|| {
                let drawn = Canvas::from_image(images.get(&thing.image)?)?.halo();
                let image = images.add(drawn.into_image());
                outlines.0.insert(thing.image.id(), image.clone());
                Some(image)
            });
            let Some(image) = image else {
                visibility.set_if_neq(Visibility::Hidden);
                return;
            };
            (image, thing.flip_x, None, *around)
        }
        None => (
            art.target_ring.clone(),
            false,
            Some(DOORSTEP),
            Anchor::CENTER,
        ),
    };
    *transform = place.compute_transform();
    transform.translation.z = match picture {
        Some(_) => transform.translation.z + IN_FRONT,
        None => crate::actor::depth(transform.translation.y),
    };
    // The outline is a pixel larger on every side, so what stands on the ground moves down by one.
    transform.translation.y += around.as_vec().y * 2.0 * transform.scale.y;
    *sprite = Sprite {
        image,
        flip_x,
        custom_size: size,
        ..default()
    };
    *anchor = around;
    visibility.set_if_neq(Visibility::Inherited);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::folk::Offer;
    use bevy::asset::AssetPlugin;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn only_what_the_key_would_act_on_is_outlined() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_resource::<Art>()
            .init_resource::<Outlines>()
            .init_resource::<Prompt>();
        let world = app.world_mut();
        let chest = Sprite::from_image(world.resource::<Art>().chest.clone());
        let place = GlobalTransform::from_xyz(50.0, 80.0, 3.0);
        let chest = world.spawn((chest, Anchor::BOTTOM_CENTER, place)).id();
        let door = world.spawn(GlobalTransform::from_xyz(7.0, 9.0, 0.0)).id();
        world.run_system_once(spawn).unwrap();
        let mut seen = |thing: Option<Entity>| {
            let text = String::new();
            world.resource_mut::<Prompt>().0 = thing.map(|thing| Offer { text, thing });
            world.run_system_once(show).unwrap();
            let mut outline = world.query_filtered::<(&Visibility, &Transform), With<Outline>>();
            let (visibility, place) = outline.single(world).unwrap();
            (*visibility != Visibility::Hidden).then_some(place.translation.truncate())
        };
        assert_eq!(seen(None), None);
        assert_eq!(seen(Some(chest)), Some(Vec2::new(50.0, 79.0)));
        assert_eq!(seen(Some(door)), Some(Vec2::new(7.0, 9.0)));
        assert_eq!(seen(None), None);
    }
}
