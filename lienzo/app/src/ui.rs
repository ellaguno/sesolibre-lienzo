//! La paleta: una fila de pinceles abajo y un botón de contemplación. En
//! contemplación la paleta se esconde; solo queda la obra.

use crate::draw::{brush_name, DrawState, Group, Layer, View, SWATCHES};
use crate::textures;
use crate::Obra;
use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::text::FontSize;
use lienzo_core::{Brush, Water};

/// Alto de la franja de la paleta. En pantalla táctil es más alta: botones de
/// dedo y dos filas.
/// Alto nominal de la paleta (una fila de iconos y una de acciones). La
/// paleta real se ajusta sola al envolver filas; para la zona muerta del
/// dibujo se usa `PaletteRoot`'s `ComputedNode`.
pub fn palette_h() -> f32 {
    icon_d() + row_h() + 30.0
}

/// Diámetro de los botones de icono.
fn icon_d() -> f32 {
    if cfg!(target_os = "android") {
        58.0
    } else {
        46.0
    }
}

fn row_h() -> f32 {
    font_px() * 2.4
}

fn font_px() -> f32 {
    if cfg!(target_os = "android") {
        16.0
    } else {
        14.0
    }
}

/// Separador en los textos. La fuente por defecto de Bevy no trae "·".
const SEP: &str = " · ";

#[derive(Component)]
pub struct PaletteRoot;

#[derive(Component)]
pub enum Action {
    Pick(Brush),
    Water(Water),
    View(View),
    Layer(Layer),
    Swatch(usize),
    Contemplate,
    Undo,
    Gallery,
    /// Abre o cierra el selector de un grupo de pinceles.
    OpenGroup(Group),
}

#[derive(Component)]
pub struct Hint;

/// El disco del botón Color: muestra el color activo.
#[derive(Component)]
pub struct ColorDot;

// Botones transparentes y sutiles: un velo claro, borde fino, texto luminoso.
const BG: Color = Color::srgba(0.0, 0.0, 0.0, 0.0);
const BTN: Color = Color::srgba(1.0, 1.0, 1.0, 0.07);
const BTN_ON: Color = Color::srgba(1.0, 1.0, 1.0, 0.24);
const BORDER: Color = Color::srgba(1.0, 1.0, 1.0, 0.22);
const BORDER_ON: Color = Color::srgba(1.0, 1.0, 1.0, 0.65);
const TXT: Color = Color::srgba(0.94, 0.97, 0.98, 0.92);
// Sobre el papel la interfaz es tinta: lo blanco no se ve.
const BTN_INK: Color = Color::srgba(0.25, 0.18, 0.10, 0.06);
const BTN_INK_ON: Color = Color::srgba(0.25, 0.18, 0.10, 0.20);
const BORDER_INK: Color = Color::srgba(0.30, 0.22, 0.14, 0.35);
const BORDER_INK_ON: Color = Color::srgba(0.30, 0.22, 0.14, 0.85);
const TXT_INK: Color = Color::srgba(0.28, 0.21, 0.13, 0.92);

/// Marca los textos e iconos de línea que cambian de blanco a tinta.
#[derive(Component)]
pub struct Inkable;

#[derive(Component)]
pub struct WaterRow;

/// Iconos de cada pincel (imagen y proporción), para los botones de grupo.
#[derive(Resource, Default)]
pub struct BrushIcons(pub std::collections::HashMap<Brush, (Handle<Image>, f32)>);

/// Botón de grupo (muestra el último pincel elegido del grupo).
#[derive(Component)]
pub struct GroupBtn(pub Group);

/// La imagen dentro del botón de grupo.
#[derive(Component)]
pub struct GroupIcon(pub Group);

/// El selector emergente de un grupo (cuadrícula de pinceles).
#[derive(Component)]
pub struct PickerPanel(pub Group);

/// Botón de salir de la contemplación (aparece al tocar).
#[derive(Component)]
pub struct ExitBtn;

#[derive(Component)]
pub struct LayerCol;

#[derive(Component)]
pub struct SwatchRow;

/// La fuente de toda la interfaz (Noto Sans, OFL).
#[derive(Resource)]
pub struct UiFont(pub Handle<Font>);

pub fn load_font(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(UiFont(assets.load("fonts/NotoSans-Variable.ttf")));
}

pub fn setup(
    mut commands: Commands,
    font: Res<UiFont>,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
) {
    // Barra de pinceles: el icono es la imagen del elemento.
    let d = icon_d();
    let sprite = |name: &'static str| -> (Handle<Image>, f32) {
        (
            assets.load(format!("sprites/cut/{name}.png")),
            crate::cards::aspect(name),
        )
    };
    let gen = |images: &mut Assets<Image>, kind: &str| -> (Handle<Image>, f32) {
        (images.add(textures::icon(kind)), 1.0)
    };
    // orden del renglón: primero color y vida (lo que un niño usa de entrada);
    // luz, relieve y ruta, al final
    const ORDER: [Brush; 29] = [
        Brush::Color,
        Brush::Kelp,
        Brush::Coral,
        Brush::Anemona,
        Brush::Cardumen,
        Brush::Medusa,
        Brush::Burbujas,
        Brush::Ballena,
        Brush::Barco,
        Brush::Farol,
        Brush::Haz,
        Brush::Arcoiris,
        Brush::Elevar,
        Brush::Hundir,
        Brush::Ruta,
        Brush::Pulpo,
        Brush::Delfin,
        Brush::Cangrejo,
        Brush::Langosta,
        Brush::Lenguado,
        Brush::Tortuga,
        Brush::Caballito,
        Brush::Estrella,
        Brush::Erizo,
        Brush::Camaron,
        Brush::Anguila,
        Brush::Gaviota,
        Brush::Pececillos,
        Brush::Varita,
    ];
    let mut icons: Vec<(Brush, Handle<Image>, f32)> = Vec::new();
    for b in ORDER.iter() {
        let (img, aspect) = match b {
            Brush::Kelp => sprite("kelp_hoja"),
            Brush::Coral => sprite("coral_a_1"),
            Brush::Anemona => sprite("anemona"),
            Brush::Cardumen => sprite("pez_b"),
            Brush::Medusa => sprite("medusa"),
            Brush::Ballena => sprite("ballena"),
            Brush::Barco => sprite("barco"),
            Brush::Burbujas => gen(&mut images, "burbujas"),
            Brush::Farol => gen(&mut images, "farol"),
            Brush::Haz => gen(&mut images, "haz"),
            Brush::Arcoiris => gen(&mut images, "arcoiris"),
            Brush::Elevar => gen(&mut images, "elevar"),
            Brush::Hundir => gen(&mut images, "hundir"),
            Brush::Ruta => gen(&mut images, "ruta"),
            Brush::Pulpo => sprite("pulpo"),
            Brush::Delfin => sprite("delfin"),
            Brush::Cangrejo => sprite("cangrejo"),
            Brush::Langosta => sprite("langosta"),
            Brush::Lenguado => sprite("lenguado"),
            Brush::Tortuga => sprite("tortuga"),
            Brush::Caballito => sprite("caballito"),
            Brush::Estrella => sprite("estrella"),
            Brush::Erizo => sprite("erizo"),
            Brush::Camaron => sprite("camaron"),
            Brush::Anguila => sprite("anguila"),
            Brush::Gaviota => sprite("gaviota"),
            Brush::Pececillos => sprite("pez_payaso"),
            Brush::Varita => gen(&mut images, "varita"),
            Brush::Color => (Handle::default(), 1.0),
        };
        icons.push((*b, img, aspect));
    }
    commands
        .spawn((
            PaletteRoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                bottom: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                justify_content: JustifyContent::End,
                align_items: AlignItems::Center,
                padding: UiRect::axes(Val::Px(8.0), Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(BG),
        ))
        .with_children(|col| {
            // una sola fila: color, criaturas, más, herramientas (y los
            // colores a la derecha cuando toca). En vertical envuelve.
            col.spawn(Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(8.0),
                row_gap: Val::Px(8.0),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|row| {
                let f = &font.0;
                // color
                row.spawn((
                    Action::Pick(Brush::Color),
                    Node {
                        width: Val::Px(d),
                        height: Val::Px(d),
                        flex_shrink: 0.0,
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(999.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(BTN),
                    BorderColor::all(BORDER),
                ))
                .with_children(|c| {
                    c.spawn((
                        ColorDot,
                        bevy::picking::Pickable::IGNORE,
                        Node {
                            width: Val::Px(d * 0.5),
                            height: Val::Px(d * 0.5),
                            border_radius: BorderRadius::all(Val::Px(999.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.9)),
                    ));
                });
                // botones de grupo: muestran el último pincel elegido
                for g in [Group::Vida, Group::Mas] {
                    row.spawn((
                        GroupBtn(g),
                        Action::OpenGroup(g),
                        Node {
                            width: Val::Px(d * 1.25),
                            height: Val::Px(d),
                            flex_shrink: 0.0,
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(999.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(2.0),
                            ..default()
                        },
                        BackgroundColor(BTN),
                        BorderColor::all(BORDER),
                    ))
                    .with_children(|c| {
                        c.spawn((
                            GroupIcon(g),
                            bevy::picking::Pickable::IGNORE,
                            ImageNode::new(Handle::default()),
                            Node {
                                width: Val::Px(d * 0.7),
                                height: Val::Px(d * 0.7),
                                ..default()
                            },
                        ));
                        c.spawn((
                            Inkable,
                            bevy::picking::Pickable::IGNORE,
                            ImageNode::new(images.add(textures::tool_icon("mas"))).with_color(TXT),
                            Node {
                                width: Val::Px(d * 0.28),
                                height: Val::Px(d * 0.28),
                                ..default()
                            },
                        ));
                    });
                }
                tool(row, f, Action::View(View::Dibujo), tool_image("dibujar", &assets, &mut images), "dibujar");
                tool(row, f, Action::View(View::Buceo), tool_image("bucear", &assets, &mut images), "bucear");
                tool(row, f, Action::Undo, tool_image("deshacer", &assets, &mut images), "deshacer");
                tool(row, f, Action::Gallery, tool_image("galeria", &assets, &mut images), "galería");
                tool(row, f, Action::Contemplate, tool_image("contemplar", &assets, &mut images), "contemplar");
                // colores (solo con pinceles de color)
                row.spawn((
                    SwatchRow,
                    Node {
                        column_gap: Val::Px(8.0),
                        align_items: AlignItems::Center,
                        margin: UiRect::left(Val::Px(8.0)),
                        ..default()
                    },
                ))
                .with_children(|sw| {
                    for (i, c) in SWATCHES.iter().enumerate() {
                        sw.spawn((
                            Action::Swatch(i),
                            Node {
                                width: Val::Px(30.0),
                                height: Val::Px(30.0),
                                border: UiRect::all(Val::Px(2.0)),
                                border_radius: BorderRadius::all(Val::Px(999.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(c[0], c[1], c[2], 0.9)),
                            BorderColor::all(BORDER),
                        ));
                    }
                });
            });
        });
    // el selector emergente: una cuadrícula por grupo, sobre la paleta; se
    // cierra al elegir o al tocar fuera
    let mut map = BrushIcons::default();
    for (b, img, aspect) in &icons {
        map.0.insert(*b, (img.clone(), *aspect));
    }
    for g in [Group::Vida, Group::Mas] {
        commands
            .spawn((
                PickerPanel(g),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(18.0),
                    right: Val::Percent(18.0),
                    bottom: Val::Px(palette_h() + 10.0),
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(8.0),
                    row_gap: Val::Px(8.0),
                    padding: UiRect::all(Val::Px(10.0)),
                    border_radius: BorderRadius::all(Val::Px(18.0)),
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.1, 0.12, 0.14, 0.35)),
            ))
            .with_children(|grid| {
                for b in g.brushes() {
                    let Some((img, aspect)) = map.0.get(b) else { continue };
                    let dd = d * 1.15;
                    let box_ = dd * 0.72;
                    let (w, h) = if *aspect >= 1.0 {
                        (box_, box_ / aspect)
                    } else {
                        (box_ * aspect, box_)
                    };
                    grid.spawn((
                        Action::Pick(*b),
                        Node {
                            width: Val::Px(dd),
                            height: Val::Px(dd),
                            flex_shrink: 0.0,
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(999.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.12)),
                        BorderColor::all(BORDER),
                    ))
                    .with_children(|c| {
                        c.spawn((
                            bevy::picking::Pickable::IGNORE,
                            ImageNode::new(img.clone()),
                            Node {
                                width: Val::Px(w),
                                height: Val::Px(h),
                                ..default()
                            },
                        ));
                    });
                }
            });
    }
    commands.insert_resource(map);
    commands
        .spawn((
            LayerCol,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(14.0),
                bottom: Val::Px(palette_h() + 12.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                ..default()
            },
        ))
        .with_children(|col| {
            for (l, k) in [
                (Layer::Superficie, "capa_superficie"),
                (Layer::Agua, "capa_agua"),
                (Layer::Fondo, "capa_fondo"),
            ] {
                tool(col, &font.0, Action::Layer(l), tool_image(k, &assets, &mut images), l.name());
            }
        });
    commands
        .spawn((
            WaterRow,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(14.0),
                top: Val::Px(12.0),
                column_gap: Val::Px(6.0),
                ..default()
            },
        ))
        .with_children(|row| {
            for w in Water::ALL {
                let lk = crate::water::raw_look(w);
                // las aguas son mundos: un disco con su cielo y su abismo
                let img = images.add(textures::water_icon(lk.top, lk.bottom));
                let d = icon_d() * 0.8;
                row.spawn((
                    Action::Water(w),
                    Node {
                        width: Val::Px(d),
                        height: Val::Px(d),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(999.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(BTN),
                    BorderColor::all(BORDER),
                ))
                .with_children(|c| {
                    c.spawn((
                        bevy::picking::Pickable::IGNORE,
                        ImageNode::new(img),
                        Node {
                            width: Val::Px(d * 0.78),
                            height: Val::Px(d * 0.78),
                            ..default()
                        },
                    ));
                });
            }
        });
    commands
        .spawn((
            ExitBtn,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(14.0),
                top: Val::Px(12.0),
                column_gap: Val::Px(8.0),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|row| {
            tool(row, &font.0, Action::Contemplate, tool_image("salir", &assets, &mut images), "salir");
            tool(row, &font.0, Action::Gallery, tool_image("galeria", &assets, &mut images), "galería");
        });
    commands.spawn((
        Hint,
        Inkable,
        // la ayuda no intercepta toques: tapaba la fila de aguas en el teléfono
        bevy::picking::Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(14.0),
            top: Val::Px(12.0),
            right: Val::Px(14.0),
            ..default()
        },
        Text::new(""),
        TextFont {
            font: font.0.clone().into(),
            font_size: FontSize::Px(font_px()),
            ..default()
        },
        TextColor(Color::srgba(0.8, 0.9, 0.95, 0.75)),
        TextShadow {
            offset: Vec2::new(1.0, 1.0),
            color: Color::srgba(0.0, 0.0, 0.0, 0.55),
        },
    ));
}

fn spacer(row: &mut ChildSpawnerCommands) {
    row.spawn(Node {
        width: Val::Px(24.0),
        ..default()
    });
}

/// Iconos de herramienta que vienen de un PNG en `assets/icons/<nombre>.png`
/// (blanco sobre transparente, 128 px; se tiñen como los demás). Los que no
/// están aquí se dibujan por código en `textures::tool_icon`.
const PNG_ICONS: &[&str] = &["dibujar", "bucear", "deshacer", "galeria", "contemplar", "salir"];

fn tool_image(name: &str, assets: &AssetServer, images: &mut Assets<Image>) -> Handle<Image> {
    if PNG_ICONS.contains(&name) {
        assets.load(format!("icons/{name}.png"))
    } else {
        images.add(textures::tool_icon(name))
    }
}

/// Botón de herramienta: cuadrado redondeado con un icono de línea. Se
/// distingue a simple vista de los pinceles (círculos con la imagen).
fn tool(
    row: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    action: Action,
    img: Handle<Image>,
    label: &str,
) {
    let d = icon_d() * 0.86;
    let fs = font_px() * 0.78;
    row.spawn((
        action,
        Node {
            min_width: Val::Px(d * 1.25),
            height: Val::Px(d + fs + 6.0),
            padding: UiRect::axes(Val::Px(6.0), Val::Px(3.0)),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(d * 0.24)),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: Val::Px(1.0),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(BTN),
        BorderColor::all(BORDER),
    ))
    .with_children(|c| {
        c.spawn((
            Inkable,
            bevy::picking::Pickable::IGNORE,
            ImageNode::new(img).with_color(TXT),
            Node {
                width: Val::Px(d * 0.58),
                height: Val::Px(d * 0.58),
                ..default()
            },
        ));
        c.spawn((
            Inkable,
            bevy::picking::Pickable::IGNORE,
            Text::new(label.to_string()),
            TextFont {
                font: font.clone().into(),
                font_size: FontSize::Px(fs),
                ..default()
            },
            TextColor(TXT),
        ));
    });
}

#[allow(dead_code)]
fn button(row: &mut ChildSpawnerCommands, font: &Handle<Font>, action: Action, label: &str) {
    row.spawn((
        action,
        Node {
            padding: UiRect::axes(Val::Px(font_px() * 0.9), Val::Px(font_px() * 0.55)),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(999.0)),
            ..default()
        },
        BackgroundColor(BTN),
        BorderColor::all(BORDER),
    ))
    .with_children(|b| {
        b.spawn((
            Text::new(label.to_string()),
            TextFont {
                font: font.clone().into(),
                font_size: FontSize::Px(font_px()),
                ..default()
            },
            TextColor(TXT),
            TextShadow {
                offset: Vec2::new(1.0, 1.0),
                color: Color::srgba(0.0, 0.0, 0.0, 0.45),
            },
        ));
    });
}

/// Cualquier pulsación sobre un nodo de interfaz bloquea el dibujo un instante:
/// un toque en un botón nunca deja un trazo debajo.
pub fn on_press(
    press: On<bevy::picking::events::PointerPress>,
    nodes: Query<(), With<ComputedNode>>,
    time: Res<Time>,
    mut st: ResMut<DrawState>,
) {
    if nodes.get(press.event().entity).is_ok() {
        st.ui_block_until = time.elapsed_secs() + 0.4;
    }
}

/// Observador global de clics sobre la paleta.
pub fn on_click(
    click: On<PointerClick>,
    q: Query<&Action>,
    mut st: ResMut<DrawState>,
    mut obra: ResMut<Obra>,
    mut gallery: ResMut<crate::gallery::Gallery>,
) {
    let Ok(action) = q.get(click.event().entity) else {
        return;
    };
    match action {
        Action::Pick(b) => st.pick(*b),
        Action::OpenGroup(g) => {
            st.picker = if st.picker == Some(*g) { None } else { Some(*g) };
        }
        Action::Water(w) => {
            if obra.scene.water != *w {
                obra.scene.water = *w;
                obra.dirty = true;
                st.title_dirty = true;
            }
        }
        Action::Contemplate => st.toggle_contemplate(),
        Action::View(v) => {
            st.view = *v;
            st.title_dirty = true;
        }
        Action::Layer(l) => {
            st.layer = *l;
            st.title_dirty = true;
        }
        Action::Swatch(i) => {
            st.swatch = *i;
            st.pick(Brush::Color);
        }
        // antes se simulaba la tecla; el pulso se perdía según el fotograma
        Action::Undo => st.undo_pending = true,
        Action::Gallery => {
            gallery.open = !gallery.open;
            gallery.rebuild = gallery.open;
        }
    }
}

/// Colores de la paleta, visibilidad en contemplación y el texto de ayuda.
/// Paneles que `refresh` muestra u oculta, agrupados: un sistema no admite
/// más de 16 parámetros. Todas las consultas de `Node` excluyen `Action`
/// (los botones) para no chocar con `buttons`.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Panels<'w, 's> {
    root: Query<'w, 's, &'static mut Node, (With<PaletteRoot>, Without<Action>)>,
    waters: Query<'w, 's, &'static mut Node, (With<WaterRow>, Without<Action>, Without<PaletteRoot>)>,
    layers: Query<
        'w,
        's,
        &'static mut Node,
        (With<LayerCol>, Without<Action>, Without<PaletteRoot>, Without<WaterRow>),
    >,
    swatches: Query<
        'w,
        's,
        &'static mut Visibility,
        (
            With<SwatchRow>,
            Without<Action>,
            Without<PaletteRoot>,
            Without<WaterRow>,
            Without<LayerCol>,
        ),
    >,
    exit: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<ExitBtn>,
            Without<Action>,
            Without<PaletteRoot>,
            Without<WaterRow>,
            Without<LayerCol>,
            Without<SwatchRow>,
        ),
    >,
    hint: Query<
        'w,
        's,
        (&'static mut Text, &'static mut Node),
        (
            With<Hint>,
            Without<Action>,
            Without<PaletteRoot>,
            Without<WaterRow>,
            Without<LayerCol>,
            Without<SwatchRow>,
            Without<ExitBtn>,
        ),
    >,
    dot: Query<'w, 's, &'static mut BackgroundColor, (With<ColorDot>, Without<Action>)>,
    palette: Query<'w, 's, &'static ComputedNode, With<PaletteRoot>>,
    icons: Res<'w, BrushIcons>,
    pickers: Query<
        'w,
        's,
        (&'static PickerPanel, &'static mut Node),
        (
            Without<Action>,
            Without<PaletteRoot>,
            Without<WaterRow>,
            Without<LayerCol>,
            Without<SwatchRow>,
            Without<ExitBtn>,
            Without<Hint>,
        ),
    >,
    group_icons: Query<
        'w,
        's,
        (&'static GroupIcon, &'static mut ImageNode, &'static mut Node),
        (
            Without<Action>,
            Without<PaletteRoot>,
            Without<WaterRow>,
            Without<LayerCol>,
            Without<SwatchRow>,
            Without<ExitBtn>,
            Without<Hint>,
            Without<PickerPanel>,
            Without<Inkable>,
        ),
    >,
    windows: Query<'w, 's, &'static Window, With<bevy::window::PrimaryWindow>>,
    paper: Res<'w, crate::paper::Paper>,
    ink_text: Query<'w, 's, &'static mut TextColor, With<Inkable>>,
    ink_img: Query<'w, 's, &'static mut ImageNode, (With<Inkable>, Without<GroupIcon>)>,
}

pub fn refresh(
    time: Res<Time>,
    st: Res<DrawState>,
    obra: Res<Obra>,
    gallery: Res<crate::gallery::Gallery>,
    mut buttons: Query<(&Action, &mut BackgroundColor, &mut BorderColor, &mut Node)>,
    mut p: Panels,
    mut hint_since: Local<f32>,
    mut hint_last: Local<String>,
    mut ink_last: Local<Option<bool>>,
) {
    // tinta sobre papel, blanco bajo el agua
    let ink = p.paper.f > 0.5;
    if *ink_last != Some(ink) {
        *ink_last = Some(ink);
        let c = if ink { TXT_INK } else { TXT };
        for mut t in p.ink_text.iter_mut() {
            t.0 = c;
        }
        for mut i in p.ink_img.iter_mut() {
            i.color = c;
        }
    }
    let (btn, btn_on, bord, bord_on) = if ink {
        (BTN_INK, BTN_INK_ON, BORDER_INK, BORDER_INK_ON)
    } else {
        (BTN, BTN_ON, BORDER, BORDER_ON)
    };
    // el selector emergente y los iconos de los botones de grupo
    let ph_real = p
        .palette
        .single()
        .map(|n| n.size().y * n.inverse_scale_factor())
        .unwrap_or_else(|_| palette_h());
    for (panel, mut node) in p.pickers.iter_mut() {
        let want = if st.picker == Some(panel.0) && !st.contemplate {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != want {
            node.display = want;
        }
        node.bottom = Val::Px(ph_real + 10.0);
    }
    for (gi, mut img, mut node) in p.group_icons.iter_mut() {
        let b = match gi.0 {
            Group::Vida => st.last_vida,
            Group::Mas => st.last_mas,
        };
        if let Some((h, aspect)) = p.icons.0.get(&b) {
            if img.image != *h {
                img.image = h.clone();
                let box_ = icon_d() * 0.7;
                let (w, hh) = if *aspect >= 1.0 {
                    (box_, box_ / aspect)
                } else {
                    (box_ * aspect, box_)
                };
                node.width = Val::Px(w);
                node.height = Val::Px(hh);
            }
        }
    }
    if let Ok(mut node) = p.exit.single_mut() {
        let show = st.contemplate && time.elapsed_secs() < st.exit_until;
        let want = if show { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
    }
    if let Ok(mut bg) = p.dot.single_mut() {
        let c = SWATCHES[st.swatch];
        bg.0 = Color::srgba(c[0], c[1], c[2], 0.95);
    }
    for (action, mut bg, mut border, mut node) in buttons.iter_mut() {
        let on = match action {
            Action::Pick(b) => *b == st.brush,
            // el botón de vista muestra la OTRA vista: un solo botón alterna
            Action::View(v) if *v == st.view => {
                node.display = Display::None;
                continue;
            }
            Action::View(_) => {
                node.display = Display::Flex;
                false
            }
            Action::Water(w) => *w == obra.scene.water,
            Action::Layer(l) => *l == st.layer,
            Action::Swatch(i) => *i == st.swatch && st.brush.uses_color(),
            Action::Contemplate => st.contemplate,
            Action::OpenGroup(g) => Group::of(st.brush) == Some(*g) || st.picker == Some(*g),
            Action::Undo | Action::Gallery => false,
        };
        if !matches!(action, Action::Swatch(_)) {
            bg.0 = if on { btn_on } else { btn };
        }
        *border = BorderColor::all(if on { bord_on } else { bord });
    }
    for mut node in p.root.iter_mut() {
        node.display = if st.contemplate {
            Display::None
        } else {
            Display::Flex
        };
    }
    for mut node in p.waters.iter_mut() {
        node.display = if st.contemplate || st.view != View::Dibujo {
            Display::None
        } else {
            Display::Flex
        };
    }
    // los colores se esconden sin que la fila se recoloque: el sitio queda
    // reservado y los demás botones no se mueven bajo el dedo
    for mut vis in p.swatches.iter_mut() {
        *vis = if st.contemplate || !st.brush.uses_color() {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
    let ph = p.palette
        .single()
        .map(|n| n.size().y * n.inverse_scale_factor())
        .unwrap_or_else(|_| palette_h());
    for mut node in p.layers.iter_mut() {
        node.display = if st.contemplate || st.view != View::Dibujo {
            Display::None
        } else {
            Display::Flex
        };
        // siempre justo encima de la paleta, mida lo que mida
        node.bottom = Val::Px(ph + 12.0);
    }
    if let Ok((mut text, mut hnode)) = p.hint.single_mut() {
        // en pantallas bajas (teléfono horizontal) la columna de capas sube
        // hasta la ayuda: la ayuda se corre a la derecha
        let short = p.windows.single().map(|w| w.height() < 560.0).unwrap_or(false);
        let layers_on = !st.contemplate && st.view == View::Dibujo;
        hnode.left = Val::Px(if short && layers_on { 118.0 } else { 14.0 });
        if st.contemplate {
            // contemplar es solo la obra
            if !text.0.is_empty() {
                text.0.clear();
            }
            return;
        }
        let titulo = if gallery.editing_title {
            format!("título: {}_   (Enter termina)", obra.scene.title)
        } else {
            if cfg!(target_os = "android") {
                crate::gallery::title_of(&obra)
            } else {
                format!("{} (T renombra)", crate::gallery::title_of(&obra))
            }
        };
        // sobre el papel no hay texto: se dibuja y ya. Al bucear, en
        // escritorio, los atajos; en el teléfono, nada.
        let s = match st.view {
            View::Dibujo => String::new(),
            View::Buceo if cfg!(target_os = "android") => String::new(),
            View::Buceo => format!(
                "{}{SEP}plano a {:.0}{SEP}V vista{SEP}izquierdo dibuja{SEP}derecho orbita{SEP}Z deshacer{SEP}S guardar{SEP}E exportar audio{SEP}N nueva{SEP}G galería{SEP}A contemplar",
                brush_name(st.brush),
                st.depth
            ),
        };
        let titulo = if cfg!(target_os = "android") && !gallery.editing_title {
            String::new()
        } else {
            titulo
        };
        let s = [titulo, s, gallery.status.clone()]
            .into_iter()
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        if *hint_last != s {
            *hint_last = s.clone();
            text.0 = s;
            *hint_since = time.elapsed_secs();
        } else if cfg!(target_os = "android")
            && !text.0.is_empty()
            && time.elapsed_secs() - *hint_since > 7.0
        {
            // en el teléfono la ayuda se retira sola: pantalla limpia
            text.0.clear();
        }
    }
}
