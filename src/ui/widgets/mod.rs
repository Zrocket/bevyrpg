use std::borrow::Cow;

use bevy::{color::palettes::css::{CRIMSON, DARK_GREEN}, ecs::system::IntoObserverSystem, feathers::palette::WHITE, prelude::*, ui_widgets::observe, ui_widgets::Button};

use crate::{ui_click, ui_hover};

pub mod anchored;
pub mod floating_window_focus;
pub mod floating_windows;
pub mod floating_window_ordering;
pub mod tooltip;
pub mod utils;
pub mod progress_bar;

pub fn dragable_test(name: impl Into<Cow<'static, str>>) -> impl Bundle {
    (
        Name::new(name),
    )
}

pub fn title_bar(name: impl Into<Cow<'static, str>>) -> impl Bundle {
    (
        Name::new(name),
        Node {
            ..default()
        },
        BackgroundColor(DARK_GREEN.into()),
    )
}

pub fn ui_root(name: impl Into<Cow<'static, str>>) -> impl Bundle {
    (
        Name::new(name),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100.0),
            height: percent(100.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(20.0),
            ..default()
        },
        BackgroundColor(CRIMSON.into()),
        // Don't block picking events for other UI roots.
        Pickable::IGNORE,
    )
}

pub fn header(text: impl Into<String>) -> impl Bundle {
    (
        Name::new("Header"),
        Text(text.into()),
    )
}

pub fn label(text: impl Into<String>) -> impl Bundle {
    label_base(text, 24.0)
}

pub fn label_small(text: impl Into<String>) -> impl Bundle {
    label_base(text, 12.0)
}

pub fn label_base(text: impl Into<String>, font_size: f32) -> impl Bundle {
    (
        Name::new("Label"),
        Text(text.into())
    )
}

pub fn button<E, /*B,*/ M, I>(text: impl Into<String>, action: I) -> impl Bundle
where
    E: EntityEvent,
    //B: Bundle,
    //M: Component,
    //I: IntoObserverSystem<E, B, M>,
    I: IntoObserverSystem<E, M>,
{
    button_base(
        text,
        action,
        (
            Node {
                width: Val::Px(380.0),
                height: Val::Px(80.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor::from(DARK_GREEN),
            observe(ui_click),
            observe(ui_hover)
        ),
    )
}

pub fn button_with_component<E, /*B,*/ M, I, C>(text: impl Into<String>, action: I, component: C) -> impl Bundle
where
    E: EntityEvent,
    //B: Bundle,
    //M: Component,
    //I: IntoObserverSystem<E, B, M>,
    I: IntoObserverSystem<E, M>,
    C: Component,
{
    button_base_with_component(
        text,
        action,
        (
            Node {
                width: Val::Px(380.0),
                height: Val::Px(80.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor::from(DARK_GREEN),
            //observe(ui_click),
            //observe(ui_hover)
        ),
        component,
    )
}

pub fn button_base<E, /*B,*/ M, I>(
    text: impl Into<String>,
    action: I,
    button_bundle: impl Bundle,
) -> impl Bundle
where
    E: EntityEvent,
    //B: Bundle,
    //M: Component,
    //I: IntoObserverSystem<E, B, M>,
    I: IntoObserverSystem<E, M>,
{
    let text = text.into();
    let action_observer = IntoObserverSystem::into_system(action);
    (
        Name::new("Button"),
        Node::default(),
        Children::spawn(SpawnWith(|parent: &mut ChildSpawner| {
            parent
                .spawn((
                    Name::new("Button Inner"),
                    Button,
                    children![(
                        Name::new("Button Text"),
                        Text(text),
                        TextFont::from_font_size(40.0),
                        // Don't bubble picking events from the text up to the button.
                        Pickable::IGNORE,
                    )],
            ))
            .insert(button_bundle)
            .observe(action_observer);
        })),
    )
}

pub fn button_base_with_component<E, /*B,*/ M, I, C>(
    text: impl Into<String>,
    action: I,
    button_bundle: impl Bundle,
    component: C,
) -> impl Bundle
where
    E: EntityEvent,
    //B: Bundle,
    //I: IntoObserverSystem<E, B, M>,
    I: IntoObserverSystem<E, M>,
    C: Component,
{
    let text = text.into();
    let action_observer = IntoObserverSystem::into_system(action);
    (
        Name::new("Button"),
        Node::default(),
        Children::spawn(SpawnWith(|parent: &mut ChildSpawner| {
            parent
                .spawn((
                    Name::new("Button Inner"),
                    Button,
                    children![(
                        Name::new("Button Text"),
                        Text(text),
                        TextFont::from_font_size(40.0),
                        // Don't bubble picking events from the text up to the button.
                        Pickable::IGNORE,
                    )],
            ))
            .insert(button_bundle)
            .insert(component)
            .observe(action_observer);
        })),
    )
}

pub fn large_button<E, B, M, I>(text: impl Into<String>, action: I) -> impl Bundle
where
    E: EntityEvent,
    B: Bundle,
    //M: Component,
    //I: IntoObserverSystem<E, B, M>,
    I: IntoObserverSystem<E, M>,
{
    button_base(
        text,
        action,
        (
            Node {
                width: Val::Px(380.0),
                height: Val::Px(80.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::MAX,
                ..default()
            },
        )
    )
}

pub fn small_button<E, /*B,*/ M, I>(text: impl Into<String>, action: I) -> impl Bundle
where
    E: EntityEvent,
    //B: Bundle,
    //M: Component,
    //I: IntoObserverSystem<E, B, M>,
    I: IntoObserverSystem<E, M>,
{
    button_base(
        text,
        action,
        Node {
            width: Val::Px(30.0),
            height: Val::Px(30.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
    )
}

pub fn plus_minus_bar<E, /*B,*/ M, I1, I2>(
    label_marker: impl Component,
    lower: I1,
    raise: I2,
) -> impl Bundle
where
    E: EntityEvent,
    //B: Bundle,
    //M: Component,
    //I1: IntoObserverSystem<E, B, M>,
    I1: IntoObserverSystem<E, M>,
    //I2: IntoObserverSystem<E, B, M>,
    I2: IntoObserverSystem<E, M>,
{
    (
        Node {
            justify_self: JustifySelf::Start,
            ..default()
        },
        children![
            (
                Node {
                    column_gap: Val::Px(4.0),
                    ..default()
                },
                children![small_button("-", lower), small_button("+", raise)]
            ),
            (
                Node {
                    padding: UiRect::horizontal(Val::Px(10.0)),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                children![(
                    (
                        Text::new("I"),
                        TextFont::from_font_size(24.0),
                        TextColor(WHITE),
                    ),
                    label_marker,
                )],
            ),
        ],
    )
}

pub fn menu_base() -> impl Bundle {
    (
        Name::new("Menu"),
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(80.),
            height: Val::Percent(80.),
            left: Val::Percent(10.),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_self: AlignSelf::Center,
            flex_wrap: FlexWrap::Wrap,
            display: Display::None,
            ..default()
        },
        BackgroundColor(CRIMSON.into()),
    )
}

pub fn menu_item() -> impl Bundle {
    (
        Node { ..default() },
        TextColor(Color::WHITE),
    )
}

