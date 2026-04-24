mod app;
mod api;
mod components;

use app::App;
use leptos::*;

fn main() {
    console_error_panic_hook::set_once();
    console_log::init_with_level(log::Level::Debug).unwrap();
    
    mount_to_body(|| {
        view! { <App/> }
    });
}
