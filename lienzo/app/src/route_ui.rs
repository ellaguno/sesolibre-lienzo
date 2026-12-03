//! La ruta de buceo sobre el papel: un hilo cerrado (la spline muestreada)
//! siempre visible al dibujar, y asas en sus puntos cuando el pincel Ruta
//! está elegido. Arrastrar un asa mueve la ruta (ver `draw::draw`).

use crate::draw::{DrawState, View};
use crate::material::CardMaterial;
use crate::world::{to_world, Billboard, Common};
use crate::Obra;
use bevy::prelude::*;
use lienzo_core::{route, Brush, Point};

#[derive(Component)]
pub struct RouteThread;

#[derive(Component)]
pub struct RouteHandle(pub usize);

/// Los puntos de control de la ruta efectiva (dibujada o automática).
pub fn route_points(scene: &lienzo_core::Scene) -> Vec<Point> {
    route::of(scene)
}

fn key(scene: &lienzo_core::Scene, st: &DrawState) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    let mut mix = |v: u64| {
        h ^= v;
        h = h.wrapping_mul(0x100000001b3);
    };
    mix(scene.strokes.len() as u64);
    mix(scene.seed);
    mix(st.route_version);
    mix((st.brush == Brush::Ruta) as u64);
    mix((st.view == View::Dibujo && !st.contemplate) as u64);
    if let Some(s) = scene
        .strokes
        .iter()
        .rev()
        .find(|s| s.brush == Brush::Ruta && s.points.len() >= 2)
    {
        for p in &s.points {
            mix(p.x.to_bits() as u64);
            mix(p.z.to_bits() as u64);
        }
    }
    h
}

pub fn refresh(
    obra: Res<Obra>,
    st: Res<DrawState>,
    common: Res<Common>,
    cam: Query<(&Transform, &Projection, &crate::orbit::Orbit), With<Camera3d>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut materials: ResMut<Assets<CardMaterial>>,
    mut last: Local<u64>,
    mut mats: Local<Option<(Handle<CardMaterial>, Handle<CardMaterial>)>>,
    mut commands: Commands,
    old: Query<Entity, Or<(With<RouteThread>, With<RouteHandle>)>>,
) {
    // tamaño en pantalla constante: unidades de mundo por píxel según la
    // distancia de la cámara (zoom del papel)
    let upp = cam
        .single()
        .ok()
        .map(|(tf, proj, o)| {
            let fov = match proj {
                Projection::Perspective(p) => p.fov,
                _ => crate::orbit::TOP_FOV,
            };
            let h = windows.single().map(|w| w.height()).unwrap_or(800.0);
            2.0 * tf.translation.distance(o.target) * (fov * 0.5).tan() / h
        })
        .unwrap_or(0.02);
    let k = key(&obra.scene, &st) ^ ((upp * 2000.0) as u64).wrapping_mul(0x9E3779B97F4A7C15);
    if *last == k {
        return;
    }
    *last = k;
    for e in old.iter() {
        commands.entity(e).despawn();
    }
    if st.view != View::Dibujo || st.contemplate {
        return;
    }
    let (thread_mat, handle_mat) = mats
        .get_or_insert_with(|| {
            // tinta sobre el papel (mezcla, no luz aditiva: sobre claro no se vería)
            (
                materials.add(CardMaterial::watercolor(
                    common.glow_tex.clone(),
                    Color::srgba(0.30, 0.22, 0.14, 0.9),
                )),
                materials.add(CardMaterial::watercolor(
                    common.glow_tex.clone(),
                    Color::srgba(0.85, 0.50, 0.15, 1.0),
                )),
            )
        })
        .clone();
    let pts = route_points(&obra.scene);
    if pts.len() < 2 {
        return;
    }
    // el hilo: la spline cerrada muestreada, puntitos tenues
    let n = (route::length(&pts) * 9.0 / (upp * 60.0).max(0.15)).clamp(24.0, 500.0) as usize;
    for i in 0..n {
        let p = to_world(route::sample(&pts, i as f32 / n as f32));
        commands.spawn((
            RouteThread,
            Mesh3d(common.quad.clone()),
            MeshMaterial3d(thread_mat.clone()),
            Transform::from_translation(Vec3::new(p.x, 0.3, p.z)).with_scale(Vec3::splat((upp * 7.0).max(0.12))),
            Billboard,
        ));
    }
    // las asas, solo con el pincel Ruta
    if st.brush == Brush::Ruta {
        for (i, p) in pts.iter().enumerate() {
            let w = to_world(*p);
            commands.spawn((
                RouteHandle(i),
                Mesh3d(common.quad.clone()),
                MeshMaterial3d(handle_mat.clone()),
                Transform::from_translation(Vec3::new(w.x, 0.35, w.z)).with_scale(Vec3::splat((upp * 26.0).max(0.4))),
                Billboard,
            ));
        }
    }
}
