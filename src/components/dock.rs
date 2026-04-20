use dioxus::prelude::*;
use dioxus_router::prelude::{navigator, use_route};
use lucide_dioxus::{House, Music, Palette, Settings};

#[allow(non_snake_case)]
#[component]
pub fn Dock() -> Element {
    let nav = navigator();
    let route = use_route::<crate::libs::routes::Route>();

    rsx! {
      div {
        class: "dock shrink-0 border-t border-base-content/10 bg-base-300/55 px-2 py-1.5 backdrop-blur-md",
        style: "position: static; inset: auto;",
        // Button Home
        button {
          class: format!("pt-0.5 {}", if matches!(route, crate::libs::routes::Route::Home {}) { "dock-active" } else { "" }),
          onclick: move |_| {
              nav.push("/");
          },
          House { class: "w-5 h-5" }
          span { class: "dock-label mt-0.5 text-[11px] leading-tight", "Home" }
        }
        // Button Soundpacks
        button {
          class: format!("pt-0.5 {}", if matches!(route, crate::libs::routes::Route::Soundpacks {}) { "dock-active" } else { "" }),
          onclick: move |_| {
              nav.push("/soundpacks");
          },
          Music { class: "w-5 h-5" }
          span { class: "dock-label mt-0.5 text-[11px] leading-tight", "Soundpacks" }
        }
        // Button Customize
        button {
          class: format!("pt-0.5 {}", if matches!(route, crate::libs::routes::Route::Customize {}) { "dock-active" } else { "" }),
          onclick: move |_| {
              nav.push("/customize");
          },
          Palette { class: "w-5 h-5" }
          span { class: "dock-label mt-0.5 text-[11px] leading-tight", "Customize" }
        }
        // Button Settings
        button {
          class: format!("pt-0.5 {}", if matches!(route, crate::libs::routes::Route::Settings {}) { "dock-active" } else { "" }),
          onclick: move |_| {
              nav.push("/settings");
          },
          Settings { class: "w-5 h-5" }
          span { class: "dock-label mt-0.5 text-[11px] leading-tight", "Settings" }
        }
      }
    }
}
