//! Sending real key events, and clicks, to a bare `VirtualDom`, for level-2 tests: they
//! bubble through the page as they do in the WebView, and say whether the default action
//! is still to happen. The renderer's event converter is supplied here, for these two.

use std::any::Any;
use std::rc::Rc;

use dioxus::dioxus_core::{ElementId, NoOpMutations};
use dioxus::html::geometry::{ClientPoint, ElementPoint, PagePoint, ScreenPoint};
use dioxus::html::input_data::{MouseButton, MouseButtonSet};
use dioxus::html::{
    HasFocusData, HasKeyboardData, HasMouseData, HtmlEventConverter, InteractionElementOffset,
    InteractionLocation, ModifiersInteraction, PlatformEventData, PointerInteraction,
    set_event_converter,
};
use dioxus::prelude::*;
use keyboard_types::{Code, Location, Modifiers};

#[derive(Clone)]
struct Pressed {
    code: Code,
    modifiers: Modifiers,
    /// The character the key prints on the layout under test; `None` is a US keyboard's.
    printed: Option<&'static str>,
    /// An input method is composing.
    composing: bool,
}

/// What a US keyboard prints for a letter key: the letter, in lower case.
pub(crate) fn us_letter(code: Code) -> Option<&'static str> {
    Some(match code {
        Code::KeyA => "a",
        Code::KeyB => "b",
        Code::KeyC => "c",
        Code::KeyD => "d",
        Code::KeyE => "e",
        Code::KeyF => "f",
        Code::KeyG => "g",
        Code::KeyH => "h",
        Code::KeyI => "i",
        Code::KeyJ => "j",
        Code::KeyK => "k",
        Code::KeyL => "l",
        Code::KeyM => "m",
        Code::KeyN => "n",
        Code::KeyO => "o",
        Code::KeyP => "p",
        Code::KeyQ => "q",
        Code::KeyR => "r",
        Code::KeyS => "s",
        Code::KeyT => "t",
        Code::KeyU => "u",
        Code::KeyV => "v",
        Code::KeyW => "w",
        Code::KeyX => "x",
        Code::KeyY => "y",
        Code::KeyZ => "z",
        _ => return None,
    })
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
            Code::ArrowLeft => Key::ArrowLeft,
            Code::ArrowRight => Key::ArrowRight,
            Code::Home => Key::Home,
            Code::End => Key::End,
            Code::Space => Key::Character(" ".into()),
            Code::F1 => Key::F1,
            Code::F6 => Key::F6,
            Code::F9 => Key::F9,
            _ => match self.printed.or_else(|| us_letter(self.code)) {
                Some(printed) => Key::Character(printed.into()),
                None => Key::Unidentified,
            },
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
        self.composing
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

/// A focus event: focus entered the element.
struct Focused;

impl HasFocusData for Focused {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// The event converter a renderer supplies; these tests send key presses, clicks and focus.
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
    fn convert_focus_data(&self, _: &PlatformEventData) -> FocusData {
        FocusData::new(Focused)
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
    send_printed(dom, element, code, None, modifiers)
}

/// [`send`] on a layout that prints `printed` on the physical key `code` (RFC-081 §8.5):
/// QWERTZ's Z is `(Code::KeyY, "z")`.
pub(crate) fn send_printed(
    dom: &mut VirtualDom,
    element: ElementId,
    code: Code,
    printed: Option<&'static str>,
    modifiers: Modifiers,
) -> bool {
    set_event_converter(Box::new(KeysOnly));
    send_event(dom, element, code, printed, modifiers, false)
}

/// [`send`] while an input method is composing (RFC-081 §8.7): the key is the input
/// method's, and no shortcut is.
pub(crate) fn send_composing(
    dom: &mut VirtualDom,
    element: ElementId,
    code: Code,
    modifiers: Modifiers,
) -> bool {
    send_event(dom, element, code, None, modifiers, true)
}

fn send_event(
    dom: &mut VirtualDom,
    element: ElementId,
    code: Code,
    printed: Option<&'static str>,
    modifiers: Modifiers,
    composing: bool,
) -> bool {
    set_event_converter(Box::new(KeysOnly));
    let data = PlatformEventData::new(Box::new(Pressed {
        code,
        modifiers,
        printed,
        composing,
    }));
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

/// A mouse event of the main button on `element`, rendered: `mousedown`, `mouseup`, `mouseenter` and `mouseleave`, for a test
/// that presses, moves and releases the pointer. `mouseenter` and `mouseleave` do not bubble, the others do.
pub(crate) fn mouse(dom: &mut VirtualDom, element: ElementId, name: &str) {
    mouse_without_rendering(dom, element, name);
    settle(dom);
}

/// [`mouse`], leaving what it changed unrendered.
pub(crate) fn mouse_without_rendering(dom: &mut VirtualDom, element: ElementId, name: &str) {
    set_event_converter(Box::new(KeysOnly));
    let data = PlatformEventData::new(Box::new(Clicked));
    let bubbles = !matches!(name, "mouseenter" | "mouseleave");
    let event: Event<dyn Any> = Event::new(Rc::new(data), bubbles);
    dom.runtime().handle_event(name, event, element);
}

/// Focus enters `element` (`focusin`, which bubbles).
pub(crate) fn focus_in(dom: &mut VirtualDom, element: ElementId) {
    set_event_converter(Box::new(KeysOnly));
    let data = PlatformEventData::new(Box::new(Focused));
    let event: Event<dyn Any> = Event::new(Rc::new(data), true);
    dom.runtime().handle_event("focusin", event, element);
    settle(dom);
}
