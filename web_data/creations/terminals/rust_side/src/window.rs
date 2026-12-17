use std::{
    mem,
    sync::{Arc, LazyLock, Mutex, Weak},
};

use wasm_bindgen::{JsCast, prelude::Closure};
use web_sys::{HtmlElement, HtmlTemplateElement, PointerEvent};

struct Shared {
    position: (i32, i32),
    state: MovementState,
    resizing_state: MovementState,
    //NOTE: This 'window' mean the browser's 'window' not this
    on_window_resize: Closure<dyn FnMut()>,
    on_resize_callbacks: Vec<Box<dyn FnMut()>>,
    on_close_callbacks: Vec<Box<dyn FnMut()>>,
    on_focus_callbacks: Vec<Box<dyn FnMut()>>,
    on_focus_lost_callbacks: Vec<Box<dyn FnMut()>>,
}

pub struct Window {
    title: String,
    container: HtmlElement,
    this: HtmlElement,
    header: HtmlElement,

    title_element: HtmlElement,
    content_element: HtmlElement,
    resize_handle_element: HtmlElement,
    state: Mutex<Shared>,
}

#[derive(Clone)]
enum MovementState {
    NotGrabbed,
    Grabbed {
        offset_x: i32,
        offset_y: i32,
        pointer_id: i32,
    },
}

const SAFE_AREA: i32 = 20;

static WINDOW: LazyLock<web_sys::Window> =
    LazyLock::new(|| web_sys::window().expect("Cannot get 'window' global"));

static BODY: LazyLock<HtmlElement> = LazyLock::new(|| {
    web_sys::window()
        .expect("Cannot get 'window' global")
        .document()
        .expect("Cannot get 'window.document'")
        .body()
        .expect("Canont get 'window.document.body'")
});

static TEMPLATE: LazyLock<HtmlTemplateElement> = LazyLock::new(|| {
    web_sys::window()
        .expect("Cannot get 'window' global")
        .document()
        .expect("Cannot get 'window.document'")
        .get_element_by_id("uwuwindowing-window")
        .expect("Cannot template elemenet for Windowing")
        .dyn_into::<HtmlTemplateElement>()
        .expect("Template element for windowing is not HTML <template>")
});

impl Drop for Window {
    fn drop(&mut self) {
        let _ = WINDOW.remove_event_listener_with_callback(
            "resize",
            self.state
                .get_mut()
                .unwrap()
                .on_window_resize
                .as_ref()
                .unchecked_ref(),
        );

        self.container
            .remove_child(&self.this)
            .expect("Cannot remove 'window'");
    }
}

impl Window {
    fn update(&self) {
        let pos = self.state.lock().unwrap().position;

        self.title_element.set_text_content(Some(&self.title));
        self.this
            .style()
            .set_property("left", &format!("{}px", pos.0))
            .expect("Cannot set 'left' property");
        self.this
            .style()
            .set_property("top", &format!("{}px", pos.1))
            .expect("Cannot set 'top' property");
    }
}

impl Window {
    pub fn new(title: &str, container: Option<&HtmlElement>) -> Arc<Window> {
        let frag = TEMPLATE
            .content()
            .clone_node_with_deep(true)
            .expect("Cannot clone Window template");

        let container = container.cloned().unwrap_or(BODY.clone());
        container
            .append_child(&frag)
            .expect("Cannot add new window into container");

        let elem = container
            .last_element_child()
            .unwrap()
            .dyn_into::<HtmlElement>()
            .unwrap();

        let title_element = elem
            .query_selector(".title")
            .expect("Cannot query for some reason to find title")
            .expect("Cannot find element with 'title' class in window")
            .dyn_into::<HtmlElement>()
            .unwrap();

        let content_element = elem
            .query_selector(".content")
            .expect("Cannot query for some reason to find content")
            .expect("Cannot find element with 'content' class in window")
            .dyn_into::<HtmlElement>()
            .unwrap();

        let header = elem
            .query_selector(".header")
            .expect("Cannot query selector for header element")
            .expect("Cannot find header element")
            .dyn_into::<HtmlElement>()
            .expect("Cannot cast into HtmlElement");

        let close_button = elem
            .query_selector(".close_button")
            .expect("Cannot query selector for close_button element")
            .expect("Cannot find close_button element")
            .dyn_into::<HtmlElement>()
            .expect("Cannot cast into HtmlElement");

        let resize_handle = elem
            .query_selector(".resize_handle")
            .expect("Cannot query selector for resize_handle element")
            .expect("Cannot find resize_handle element")
            .dyn_into::<HtmlElement>()
            .expect("Cannot cast into HtmlElement");

        let ret = Arc::new_cyclic(|weak: &Weak<Window>| {
            let ret2 = weak.clone();
            let event_handler =
                Closure::<dyn FnMut(PointerEvent)>::new(move |event: PointerEvent| {
                    let ret2 = ret2.upgrade().unwrap();
                    ret2.focus();

                    // https://developer.mozilla.org/en-US/docs/Web/API/MouseEvent/buttons
                    if event.buttons() & 0x01 == 0 {
                        // Left/primary button wasnt clicked dont drag
                        return;
                    }

                    if let Some(target) = event.target() {
                        let target = target
                            .dyn_into::<HtmlElement>()
                            .expect("Event target is not an HtmlElement");
                        let nearest_button = target
                            .closest("button")
                            .expect("Cannot find nearest ancestor of the target");

                        let nearest_button_current = ret2
                            .this
                            .closest("button")
                            .expect("Cannot try find button ancestor of the header");

                        match (nearest_button, nearest_button_current) {
                            (None, None) => {
                                // Clicked on the 'header' as intended
                                // let the drag happen
                            }
                            (None, Some(_)) => panic!("uhhhhh what?"),

                            // Clicked on button in header
                            (Some(_), None) => return,
                            (Some(x), Some(y)) => {
                                if x == y {
                                    // The header is clicked, let drag happen
                                } else {
                                    // a button inside header was clicked, do nothing
                                    return;
                                }
                            }
                        }
                    }

                    let mut state = ret2.state.lock().unwrap();
                    let offset_x = event.client_x() - state.position.0;
                    let offset_y = event.client_y() - state.position.1;
                    if matches!(state.state, MovementState::NotGrabbed) {
                        state.state = MovementState::Grabbed {
                            offset_x,
                            offset_y,
                            pointer_id: event.pointer_id(),
                        };
                    }

                    ret2.header
                        .set_pointer_capture(event.pointer_id())
                        .expect("Cannot capture pointer");
                });
            header
                .add_event_listener_with_callback(
                    "pointerdown",
                    event_handler.as_ref().unchecked_ref(),
                )
                .expect("Cannot listen for pointerdown event");
            mem::forget(event_handler);

            let ret2 = weak.clone();
            let event_handler =
                Closure::<dyn FnMut(PointerEvent)>::new(move |event: PointerEvent| {
                    let ret2 = ret2.upgrade().unwrap();
                    let state = ret2.state.lock().unwrap();
                    if let MovementState::Grabbed {
                        offset_x, offset_y, ..
                    } = state.state.clone()
                    {
                        drop(state);
                        ret2.set_pos(event.client_x() - offset_x, event.client_y() - offset_y);
                    }
                });
            header
                .add_event_listener_with_callback(
                    "pointermove",
                    event_handler.as_ref().unchecked_ref(),
                )
                .expect("Cannot listen for pointermove event");
            mem::forget(event_handler);

            let ret2 = weak.clone();
            let event_handler =
                Closure::<dyn FnMut(PointerEvent)>::new(move |event: PointerEvent| {
                    let ret2 = ret2.upgrade().unwrap();
                    let mut state = ret2.state.lock().unwrap();
                    if let MovementState::Grabbed {
                        offset_x,
                        offset_y,
                        pointer_id,
                    } = state.state.clone()
                    {
                        state.state = MovementState::NotGrabbed;
                        drop(state);
                        ret2.set_pos(event.client_x() - offset_x, event.client_y() - offset_y);
                        if ret2.header.has_pointer_capture(pointer_id) {
                            ret2.header
                                .release_pointer_capture(pointer_id)
                                .expect("Cannot release pointer capture");
                        }
                    }
                });

            header
                .add_event_listener_with_callback(
                    "pointercancel",
                    event_handler.as_ref().unchecked_ref(),
                )
                .expect("Cannot listen for pointercancel event");
            header
                .add_event_listener_with_callback(
                    "pointerup",
                    event_handler.as_ref().unchecked_ref(),
                )
                .expect("Cannot listen for pointerup event");
            header
                .add_event_listener_with_callback(
                    "lostpointercapture",
                    event_handler.as_ref().unchecked_ref(),
                )
                .expect("Cannot listen for pointerup event");
            mem::forget(event_handler);

            let ret2 = weak.clone();
            let on_window_resize = Closure::<dyn FnMut()>::new(move || {
                let ret2 = ret2.upgrade().unwrap();
                let state = ret2.state.lock().unwrap();
                let (x, y) = state.position;
                drop(state);
                ret2.set_pos(x, y);
            });
            WINDOW
                .add_event_listener_with_callback(
                    "resize",
                    on_window_resize.as_ref().unchecked_ref(),
                )
                .expect("Cannot listen for window resize event");

            let ret2 = weak.clone();
            let event_handler = Closure::<dyn FnMut()>::new(move || {
                let ret2 = ret2.upgrade().unwrap();
                ret2.state
                    .lock()
                    .unwrap()
                    .on_close_callbacks
                    .iter_mut()
                    .for_each(|x| x());
            });
            close_button
                .add_event_listener_with_callback("click", event_handler.as_ref().unchecked_ref())
                .expect("Cannot listen for click event for close button");
            mem::forget(event_handler);

            let ret2 = weak.clone();
            let event_handler = Closure::<dyn FnMut()>::new(move || {
                let ret2 = ret2.upgrade().unwrap();
                ret2.set_unfocused();
                ret2.state
                    .lock()
                    .unwrap()
                    .on_focus_lost_callbacks
                    .iter_mut()
                    .for_each(|x| x());
                web_sys::console::info_1(&"Unfocused".into());
            });
            elem.add_event_listener_with_callback(
                "focusout",
                event_handler.as_ref().unchecked_ref(),
            )
            .expect("Cannot listen for focusout for window");
            mem::forget(event_handler);

            let ret2 = weak.clone();
            let event_handler = Closure::<dyn FnMut()>::new(move || {
                let ret2 = ret2.upgrade().unwrap();
                ret2.set_focused();
                ret2.state
                    .lock()
                    .unwrap()
                    .on_focus_callbacks
                    .iter_mut()
                    .for_each(|x| x());
                web_sys::console::info_1(&"Focused".into());
            });
            elem.add_event_listener_with_callback(
                "focusin",
                event_handler.as_ref().unchecked_ref(),
            )
            .expect("Cannot listen for focusin for window");
            mem::forget(event_handler);

            let ret2 = weak.clone();
            let event_handler =
                Closure::<dyn FnMut(PointerEvent)>::new(move |event: PointerEvent| {
                    let ret2 = ret2.upgrade().unwrap();
                    let size = ret2.get_size();
                    let mut state = ret2.state.lock().unwrap();
                    let offset_x = (state.position.0 + size.0) - event.client_x();
                    let offset_y = (state.position.1 + size.1) - event.client_y();

                    if matches!(state.resizing_state, MovementState::NotGrabbed) {
                        state.resizing_state = MovementState::Grabbed {
                            offset_x,
                            offset_y,
                            pointer_id: event.pointer_id(),
                        };
                    }

                    ret2.resize_handle_element
                        .set_pointer_capture(event.pointer_id())
                        .expect("Cannot capture pointer");
                });
            resize_handle
                .add_event_listener_with_callback(
                    "pointerdown",
                    event_handler.as_ref().unchecked_ref(),
                )
                .expect("Cannot listen for pointerdown event");
            mem::forget(event_handler);

            let ret2 = weak.clone();
            let event_handler =
                Closure::<dyn FnMut(PointerEvent)>::new(move |event: PointerEvent| {
                    let ret2 = ret2.upgrade().unwrap();
                    let state = ret2.state.lock().unwrap();
                    if let MovementState::Grabbed {
                        offset_x, offset_y, ..
                    } = state.resizing_state.clone()
                    {
                        let new_size_x =
                            u32::try_from(event.client_x() - state.position.0 + offset_x)
                                .unwrap_or(0);
                        let new_size_y =
                            u32::try_from(event.client_y() - state.position.1 + offset_y)
                                .unwrap_or(0);
                        drop(state);
                        ret2.set_size(new_size_x, new_size_y);
                    }
                });
            resize_handle
                .add_event_listener_with_callback(
                    "pointermove",
                    event_handler.as_ref().unchecked_ref(),
                )
                .expect("Cannot listen for pointermove event");
            mem::forget(event_handler);

            let ret2 = weak.clone();
            let event_handler =
                Closure::<dyn FnMut(PointerEvent)>::new(move |event: PointerEvent| {
                    let ret2 = ret2.upgrade().unwrap();
                    let mut state = ret2.state.lock().unwrap();
                    if let MovementState::Grabbed {
                        offset_x,
                        offset_y,
                        pointer_id,
                    } = state.resizing_state.clone()
                    {
                        state.resizing_state = MovementState::NotGrabbed;

                        let new_size_x =
                            u32::try_from(event.client_x() - state.position.0 + offset_x)
                                .unwrap_or(0);
                        let new_size_y =
                            u32::try_from(event.client_y() - state.position.1 + offset_y)
                                .unwrap_or(0);
                        drop(state);
                        ret2.set_size(new_size_x, new_size_y);

                        if ret2.resize_handle_element.has_pointer_capture(pointer_id) {
                            ret2.resize_handle_element
                                .release_pointer_capture(pointer_id)
                                .expect("Cannot release pointer capture");
                        }
                    }
                });

            resize_handle
                .add_event_listener_with_callback(
                    "pointercancel",
                    event_handler.as_ref().unchecked_ref(),
                )
                .expect("Cannot listen for pointercancel event");
            resize_handle
                .add_event_listener_with_callback(
                    "pointerup",
                    event_handler.as_ref().unchecked_ref(),
                )
                .expect("Cannot listen for pointerup event");
            resize_handle
                .add_event_listener_with_callback(
                    "lostpointercapture",
                    event_handler.as_ref().unchecked_ref(),
                )
                .expect("Cannot listen for pointerup event");
            mem::forget(event_handler);

            Window {
                title: title.to_string(),
                container,
                this: elem,
                state: Mutex::new(Shared {
                    position: (0, 0),
                    state: MovementState::NotGrabbed,
                    on_window_resize,
                    on_resize_callbacks: Vec::new(),
                    on_close_callbacks: Vec::new(),
                    on_focus_callbacks: Vec::new(),
                    on_focus_lost_callbacks: Vec::new(),
                    resizing_state: MovementState::NotGrabbed,
                }),
                header,
                title_element,
                content_element,
                resize_handle_element: resize_handle,
            }
        });

        ret.set_size(200, 200);
        ret.update();
        ret
    }

    pub fn set_size(&self, width: u32, height: u32) {
        self.this
            .style()
            .set_property("width", &format!("{}px", width))
            .expect("Cannot set 'width' property");
        self.this
            .style()
            .set_property("height", &format!("{}px", height))
            .expect("Cannot set 'height' property");

        self.state
            .lock()
            .unwrap()
            .on_resize_callbacks
            .iter_mut()
            .for_each(|x| x());
    }

    pub fn get_size(&self) -> (i32, i32) {
        (self.this.offset_width(), self.this.offset_height())
    }

    pub fn set_pos(&self, mut x: i32, mut y: i32) {
        let win_height = WINDOW
            .inner_height()
            .expect("Cannot get inner height")
            .as_f64()
            .expect("Cannot cast height into f64") as i32;
        let win_width = WINDOW
            .inner_width()
            .expect("Cannot get inner width")
            .as_f64()
            .expect("Cannot cast width into f64") as i32;

        let size = self.get_size();
        x = x.clamp(-(size.0 - 150), win_width - SAFE_AREA);
        y = y.clamp(SAFE_AREA, win_height - SAFE_AREA);

        self.state.lock().unwrap().position = (x, y);
        self.update();
    }

    pub fn get_content(&self) -> &HtmlElement {
        &self.content_element
    }

    pub fn on_resize<F: FnMut() + 'static>(&self, callback: F) {
        self.state
            .lock()
            .unwrap()
            .on_resize_callbacks
            .push(Box::new(callback));
    }

    pub fn on_close<F: FnMut() + 'static>(&self, callback: F) {
        self.state
            .lock()
            .unwrap()
            .on_close_callbacks
            .push(Box::new(callback));
    }

    pub fn set_focused(&self) {
        let _ = self.this.class_list().remove_1("unfocused");
    }

    pub fn set_unfocused(&self) {
        let _ = self.this.class_list().add_1("unfocused");
    }

    fn focus(&self) {
        self.this.focus().expect("Cannot call focus on HtmlElement");
    }

    pub fn on_focus<F: FnMut() + 'static>(&self, callback: F) {
        self.state
            .lock()
            .unwrap()
            .on_focus_callbacks
            .push(Box::new(callback));
    }

    pub fn on_focus_lost<F: FnMut() + 'static>(&self, callback: F) {
        self.state
            .lock()
            .unwrap()
            .on_focus_lost_callbacks
            .push(Box::new(callback));
    }

    pub fn set_z_index(&self, index: i32) {
        self.this
            .style()
            .set_property("z-index", &index.to_string())
            .expect("Cannot set z-index");
    }
}
