use std::{cell::RefCell, collections::HashSet, mem, sync::Arc};

use by_address::ByThinAddress;
use wasm_bindgen::{
    JsCast,
    prelude::{Closure, wasm_bindgen},
};
use web_sys::HtmlElement;

use crate::{window::Window, xterm::XTerm};

mod window;
mod xterm;

thread_local! {
    static ACTIVE_WINDOWS: RefCell<HashSet<ByThinAddress<Arc<TerminalWindow>>>> =
        RefCell::new(HashSet::new());
}

#[wasm_bindgen]
pub fn call_to_rust() {
    let closure = Closure::<dyn FnMut()>::new(|| {
        ACTIVE_WINDOWS.with_borrow_mut(|x| {
            let win = Arc::new(TerminalWindow::new(
                &format!("Window number #{}", x.len()),
                None,
            ));

            win.0.set_pos(50, 90);
            win.1
                .writeln(&format!("Hi I'm terminal number #{}", x.len()));
            win.1.writeln("This terminal doesnt accept any input :<");

            let win_weak = Arc::downgrade(&win);
            win.0.on_close(move || {
                let upgraded = win_weak.upgrade().unwrap();
                ACTIVE_WINDOWS.with_borrow_mut(|x| x.remove(&ByThinAddress(upgraded)));
            });

            x.insert(ByThinAddress(win));
        });
    });

    web_sys::window()
        .unwrap()
        .document()
        .unwrap()
        .get_element_by_id("open_window")
        .unwrap()
        .add_event_listener_with_callback("click", closure.as_ref().unchecked_ref())
        .unwrap();

    mem::forget(closure);
}

struct TerminalWindow(Arc<Window>, Arc<XTerm>);

impl TerminalWindow {
    pub fn new(title: &str, container: Option<&HtmlElement>) -> Self {
        let window = Window::new(title, container);

        let term =
            Arc::new(XTerm::new(window.get_content()).expect("Cannot initialize XTerm terminal"));

        let term2 = term.clone();
        window.on_resize(move || {
            term2.fit();
        });

        Self(window, term)
    }
}
