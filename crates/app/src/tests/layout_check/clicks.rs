//! A click sent to the real `App` in a `VirtualDom`: how a menu is opened for the layout check. The
//! element is found by a value one of its dynamic attributes was given.

use std::any::Any;
use std::rc::Rc;

use dioxus::dioxus_core::{AttributeValue, ElementId, Mutation, Mutations};
use dioxus::html::geometry::{ClientPoint, ElementPoint, PagePoint, ScreenPoint};
use dioxus::html::input_data::{MouseButton, MouseButtonSet};
use dioxus::html::{
    HasMouseData, HtmlEventConverter, InteractionElementOffset, InteractionLocation,
    ModifiersInteraction, PlatformEventData, PointerInteraction, set_event_converter,
};
use dioxus::prelude::*;
use keyboard_types::Modifiers;

/// The element each `attribute` value beginning with `prefix` was last given to, in the order set.
pub(super) fn element_with(edits: &Mutations, attribute: &str, prefix: &str) -> Option<ElementId> {
    edits.edits.iter().find_map(|edit| match edit {
        Mutation::SetAttribute {
            name,
            value: AttributeValue::Text(value),
            id,
            ..
        } if *name == attribute && value.starts_with(prefix) => Some(*id),
        _ => None,
    })
}

pub(super) fn click(dom: &mut VirtualDom, element: ElementId) {
    set_event_converter(Box::new(ClicksOnly));
    let data = PlatformEventData::new(Box::new(Clicked));
    let event: Event<dyn Any> = Event::new(Rc::new(data), true);
    dom.runtime().handle_event("click", event, element);
}

#[derive(Clone)]
struct Clicked;

impl InteractionLocation for Clicked {
    fn client_coordinates(&self) -> ClientPoint {
        ClientPoint::zero()
    }
    fn screen_coordinates(&self) -> ScreenPoint {
        ScreenPoint::zero()
    }
    fn page_coordinates(&self) -> PagePoint {
        PagePoint::zero()
    }
}

impl InteractionElementOffset for Clicked {
    fn element_coordinates(&self) -> ElementPoint {
        ElementPoint::zero()
    }
}

impl ModifiersInteraction for Clicked {
    fn modifiers(&self) -> Modifiers {
        Modifiers::empty()
    }
}

impl PointerInteraction for Clicked {
    fn trigger_button(&self) -> Option<MouseButton> {
        Some(MouseButton::Primary)
    }
    fn held_buttons(&self) -> MouseButtonSet {
        MouseButtonSet::empty()
    }
}

impl HasMouseData for Clicked {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

struct ClicksOnly;

macro_rules! not_sent {
    ($($method:ident => $data:ty),* $(,)?) => {
        $(fn $method(&self, _: &PlatformEventData) -> $data {
            unreachable!("only clicks are sent here")
        })*
    };
}

impl HtmlEventConverter for ClicksOnly {
    fn convert_mouse_data(&self, _: &PlatformEventData) -> MouseData {
        MouseData::new(Clicked)
    }
    not_sent!(
        convert_animation_data => AnimationData,
        convert_cancel_data => CancelData,
        convert_clipboard_data => ClipboardData,
        convert_composition_data => CompositionData,
        convert_drag_data => DragData,
        convert_focus_data => FocusData,
        convert_form_data => FormData,
        convert_image_data => ImageData,
        convert_keyboard_data => KeyboardData,
        convert_media_data => MediaData,
        convert_mounted_data => MountedData,
        convert_pointer_data => PointerData,
        convert_resize_data => ResizeData,
        convert_scroll_data => ScrollData,
        convert_selection_data => SelectionData,
        convert_toggle_data => ToggleData,
        convert_touch_data => TouchData,
        convert_transition_data => TransitionData,
        convert_visible_data => VisibleData,
        convert_wheel_data => WheelData,
    );
}
