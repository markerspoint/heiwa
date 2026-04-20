use crate::libs::audio::AudioContext;
use crate::utils::config::use_config;
use dioxus::prelude::*;
use futures_timer::Delay;
use lucide_dioxus::{ChevronDown, Keyboard, Mouse};
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone, PartialEq, Copy, Debug)]
pub enum SelectorType {
    Keyboard,
    Mouse,
}

#[derive(Props, Clone, PartialEq)]
pub struct SoundpackSelectorProps {
    pub soundpack_type: SelectorType,
    pub icon: Element,
    pub label: String,
}

#[component]
pub fn SoundpackSelector(props: SoundpackSelectorProps) -> Element {
    rsx! {
      div { class: "space-y-1",
        div { class: "flex items-center gap-2 text-sm font-bold text-base-content/80",
          {props.icon}
          "{props.label}"
        }
        SoundpackDropdown { soundpack_type: props.soundpack_type }
      }
    }
}

#[component]
fn SoundpackDropdown(soundpack_type: SelectorType) -> Element {
    // Use audio context from the layout provider
    let audio_ctx: Arc<AudioContext> = use_context();

    // Use the new event-driven app state
    use crate::state::app::use_app_state;
    let app_state = use_app_state();
    let (config, update_config) = use_config();

    // UI state
    let error = use_signal(String::new);
    let mut is_open = use_signal(|| false);
    let is_loading = use_signal(|| false);

    // Use global app state for soundpacks
    let soundpacks = use_memo(move || app_state.get_soundpacks());

    // Get current soundpack based on type
    let current = use_memo(move || {
        let config = config();
        match soundpack_type {
            SelectorType::Keyboard => config.keyboard_soundpack.clone(),
            SelectorType::Mouse => config.mouse_soundpack.clone(),
        }
    }); // Filter soundpacks by type, then sort by last_modified
    let filtered_soundpacks = use_memo(move || {
        let all_packs = soundpacks();
        let mut type_filtered_packs: Vec<_> = all_packs
            .into_iter()
            .filter(|pack| match soundpack_type {
                SelectorType::Keyboard => {
                    pack.soundpack_type == crate::state::soundpack::SoundpackType::Keyboard
                }
                SelectorType::Mouse => {
                    pack.soundpack_type == crate::state::soundpack::SoundpackType::Mouse
                }
            })
            .collect();
        // Sort by last_modified in descending order (most recent first)
        type_filtered_packs.sort_by(|a, b| b.last_modified.cmp(&a.last_modified));
        type_filtered_packs
    });
    let current_soundpack = use_memo(
        move || {
            soundpacks()
                .into_iter()
                .find(|pack| pack.folder_path == current())
        }, // Use folder_path for comparison
    ); // Get placeholder text based on type
    let (placeholder_text, no_soundpack_text) = match soundpack_type {
        SelectorType::Keyboard => ("Select a keyboard soundpack...", "No soundpacks available"),
        SelectorType::Mouse => ("Select a mouse soundpack...", "No soundpacks available"),
    };

    // Check if there are any soundpacks available for this type
    let has_soundpacks = use_memo(move || {
        soundpacks().into_iter().any(|pack| match soundpack_type {
            SelectorType::Keyboard => {
                pack.soundpack_type == crate::state::soundpack::SoundpackType::Keyboard
            }
            SelectorType::Mouse => {
                pack.soundpack_type == crate::state::soundpack::SoundpackType::Mouse
            }
        })
    });

    rsx! {
      div { class: "space-y-1.5",
        div { class: "relative w-full",
          // Dropdown toggle button
          button {
            id: format!("soundpack-btn-{:?}", soundpack_type),
            class: format!(
                "w-full btn btn-soft justify-start gap-2.5 h-12 rounded-box {}",
                if is_open() { "btn-active" } else { "" },
            ),
            disabled: is_loading() || !has_soundpacks(),
            onclick: move |_| {
                if has_soundpacks() {
                    is_open.set(!is_open());
                }
            },
            div { class: "flex items-center gap-2.5 flex-1 ",
              if !has_soundpacks() {
                div { class: "text-base-content/50 text-sm", "{no_soundpack_text}" }
              } else if let Some(pack) = current_soundpack() {
                div { class: "flex-1 min-w-0 text-left",
                  div { class: "font-medium line-clamp-1 text-base-content text-sm leading-tight",
                    "{pack.name}"
                  }
                }
                if is_loading() {
                  span { class: "loading loading-spinner loading-sm" }
                }
              } else {
                div { class: "text-base-content/50 text-sm", "{placeholder_text}" }
              }
            }
            ChevronDown {
              class: format!(
                  "w-4 h-4 transition-transform {}",
                  if is_open() { "rotate-180" } else { "" },
              ),
            }
          }
          // Dropdown panel
          if is_open() && has_soundpacks() {
            div {
              class: "bg-base-200 border border-base-300 rounded-box shadow-lg z-50 ",
              style: "position: absolute; top: calc(100% + 4px); left: 0; width: 100%;",
              // Soundpack list
              div { class: "overflow-y-auto max-h-50",
                if filtered_soundpacks.read().is_empty() {
                  div { class: "p-4 text-center text-base-content/50",
                    "{no_soundpack_text}"
                  }
                } else {
                  for pack in filtered_soundpacks.read().iter() {
                    button {
                      key: "{pack.id}",
                      class: format!(
                          "w-full px-3 rounded-none py-1.5 text-left btn btn-sm justify-start gap-2.5 border-b border-base-300 last:border-b-0 h-auto min-h-0 {}",
                          if pack.folder_path == current() { "btn-disabled" } else { "btn-ghost" },
                      ),
                      disabled: pack.folder_path == current(),
                      // Use folder_path for comparison
                      onclick: {
                          let pack_id = pack.folder_path.clone();
                          let mut error = error.clone();
                          let soundpacks = soundpacks.clone();
                          let mut is_open = is_open.clone();
                          let is_loading = is_loading.clone();
                          let audio_ctx = audio_ctx.clone();
                          let update_config = update_config.clone();
                          let soundpack_type_click = soundpack_type.clone();
                          move |_| {
                              is_open.set(false);
                              error.set(String::new());
                              if let Some(_) = soundpacks().iter().find(|p| p.folder_path == pack_id) {
                                  let pack_id_clone = pack_id.clone();
                                  let soundpack_type_clone = soundpack_type_click.clone();
                                  update_config(
                                      Box::new(move |config| {
                                          match soundpack_type_clone {
                                              SelectorType::Keyboard => {
                                                  config.keyboard_soundpack = pack_id_clone;
                                              }
                                              SelectorType::Mouse => {
                                                  config.mouse_soundpack = pack_id_clone;
                                              }
                                          }
                                      }),
                                  );
                                  let pack_id_async = pack_id.clone();
                                  let audio_ctx_async = audio_ctx.clone();
                                  let mut error_async = error.clone();
                                  let mut is_loading_async = is_loading.clone();
                                  let soundpack_type_async = soundpack_type_click.clone();
                                  spawn(async move {
                                      is_loading_async.set(true);
                                      Delay::new(Duration::from_millis(1)).await;
                                      let result = match soundpack_type_async {
                                          SelectorType::Keyboard => {
                                              crate::libs::audio::load_keyboard_soundpack(
                                                  &audio_ctx_async,
                                                  &pack_id_async,
                                              )
                                          }
                                          SelectorType::Mouse => {
                                              crate::libs::audio::load_mouse_soundpack(
                                                  &audio_ctx_async,
                                                  &pack_id_async,
                                              )
                                          }
                                      };
                                      match result {
                                          Ok(_) => {}
                                          Err(e) => {
                                              let type_str = match soundpack_type_async {
                                                  SelectorType::Keyboard => "keyboard",
                                                  SelectorType::Mouse => "mouse",
                                              };
                                              error_async
                                                  .set(
                                                      format!("Failed to load {} soundpack: {}", type_str, e),
                                                  );
                                          }
                                      }
                                      is_loading_async.set(false);
                                  });
                              }
                          }
                      },
                      div { class: "flex items-center justify-between gap-2",
                        div { class: "flex-1 min-w-0",
                          div { class: "text-xs font-medium line-clamp-1 text-base-content leading-tight",
                            "{pack.name}"
                          }
                        }
                      }
                    }
                  }
                }
              }
            }
          }
        }
        // Click outside to close
        if is_open() && has_soundpacks() {
          div {
            class: "fixed inset-0 z-40",
            onclick: move |_| {
                is_open.set(false);
            },
          }
        }

        // Error display
        if !error().is_empty() {
          div { class: "text-xs text-error mt-1", "{error}" }
        }
      }
    }
}

// Wrapper components for keyboard and mouse soundpack selectors

#[component]
pub fn KeyboardSoundpackSelector() -> Element {
    rsx! {
        SoundpackSelector {
            soundpack_type: SelectorType::Keyboard,
            label: "Keyboard".to_string(),
            icon: rsx! {
                Keyboard { class: "w-4 h-4" }
            },
        }
    }
}

#[component]
pub fn MouseSoundpackSelector() -> Element {
    rsx! {
        SoundpackSelector {
            soundpack_type: SelectorType::Mouse,
            label: "Mouse".to_string(),
            icon: rsx! {
                Mouse { class: "w-4 h-4" }
            },
        }
    }
}
