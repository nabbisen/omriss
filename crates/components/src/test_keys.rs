//! Sending real key events, and clicks, to a bare `VirtualDom`, for level-2 tests: they
//! bubble through the page as they do in the WebView, and say whether the default action
//! is still to happen. The renderer's event converter is supplied here, for these two.

use std::any::Any;
use std::rc::Rc;

use dioxus::dioxus_core::{ElementId, NoOpMutations};
use dioxus::html::geometry::{ClientPoint, ElementPoint, PagePoint, ScreenPoint};
use dioxus::html::input_data::{MouseButton, MouseButtonSet};
use dioxus::html::{
    HasKeyboardData, HasMouseData, HtmlEventConverter, InteractionElementOffset,
    InteractionLocation, ModifiersInteraction, PlatformEventData, PointerInteraction,
    set_event_converter,
};
use dioxus::prelude::*;
use keyboard_types::{Code, Location, Modifiers};

#[derive(Clone)]
struct Pressed {
    code: Code,
    modifiers: Modifiers,
}

impl ModifiersInteraction for Pressed {
    fn modifiers(&self) -> Modifiers {
        self.modifiers
    }
}

impl HasKeyboardData for Pressed {
    fn key(&self) -> Key {
        match self.code {
            Code::Enter => Key::Enter,
            Code::ArrowUp => Key::ArrowUp,
            Code::ArrowDown => Key::ArrowDown,
            Code::Escape => Key::Escape,
            Code::KeyY => Key::Character("y".into()),
            Code::KeyZ => Key::Character("z".into()),
            _ => Key::Unidentified,
        }
    }
    fn code(&self) -> Code {
        self.code
    }
    fn location(&self) -> Location {
        Location::Standard
    }
    fn is_auto_repeating(&self) -> bool {
        false
    }
    fn is_composing(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// A plain click of the main button, wherever.
#[derive(Clone)]
struct Clicked;

impl ModifiersInteraction for Clicked {
    fn modifiers(&self) -> Modifiers {
        Modifiers::empty()
    }
}

impl InteractionLocation for Clicked {
    fn client_coordinates(&self) -> ClientPoint {
        ClientPoint::new(0.0, 0.0)
    }
    fn screen_coordinates(&self) -> ScreenPoint {
        ScreenPoint::new(0.0, 0.0)
    }
    fn page_coordinates(&self) -> PagePoint {
        PagePoint::new(0.0, 0.0)
    }
}

impl InteractionElementOffset for Clicked {
    fn element_coordinates(&self) -> ElementPoint {
        ElementPoint::new(0.0, 0.0)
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

/// The event converter a renderer supplies; these tests send key presses and clicks.
struct KeysOnly;

macro_rules! not_sent {
    ($($method:ident => $data:ty),* $(,)?) => {
        $(fn $method(&self, _: &PlatformEventData) -> $data {
            unimplemented!("only key presses and clicks are sent")
        })*
    };
}

impl HtmlEventConverter for KeysOnly {
    fn convert_keyboard_data(&self, event: &PlatformEventData) -> KeyboardData {
        KeyboardData::new(event.downcast::<Pressed>().expect("a key press").clone())
    }
    fn convert_mouse_data(&self, event: &PlatformEventData) -> MouseData {
        MouseData::new(event.downcast::<Clicked>().expect("a click").clone())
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

/// Lets the page render what an event changed.
pub(crate) fn settle(dom: &mut VirtualDom) {
    for _ in 0..5 {
        dom.render_immediate(&mut NoOpMutations);
    }
}

/// Sends `keydown` to `element`, as with focus there. Returns whether the element's own
/// default (a button's click for Enter, a box's own undo) is still to happen.
pub(crate) fn send(
    dom: &mut VirtualDom,
    element: ElementId,
    code: Code,
    modifiers: Modifiers,
) -> bool {
    set_event_converter(Box::new(KeysOnly));
    let data = PlatformEventData::new(Box::new(Pressed { code, modifiers }));
    let event: Event<dyn Any> = Event::new(Rc::new(data), true);
    dom.runtime()
        .handle_event("keydown", event.clone(), element);
    settle(dom);
    event.default_action_enabled()
}

/// [`send`] with nothing held.
pub(crate) fn press(dom: &mut VirtualDom, element: ElementId, code: Code) -> bool {
    send(dom, element, code, Modifiers::empty())
}

/// Clicks `element`. Nothing is rendered before the handler runs, so a handler made at
/// the last render is the one clicked, as with a click that beats the next frame.
pub(crate) fn click(dom: &mut VirtualDom, element: ElementId) {
    click_without_rendering(dom, element);
    settle(dom);
}

/// [`click`], leaving what it changed unrendered, for a test that reads the render.
pub(crate) fn click_without_rendering(dom: &mut VirtualDom, element: ElementId) {
    set_event_converter(Box::new(KeysOnly));
    let data = PlatformEventData::new(Box::new(Clicked));
    let event: Event<dyn Any> = Event::new(Rc::new(data), true);
    dom.runtime().handle_event("click", event, element);
}
