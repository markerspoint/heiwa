use crate::components::logo::Logo;
use crate::components::soundpack_selector::{KeyboardSoundpackSelector, MouseSoundpackSelector};
use crate::components::volume_slider::{KeyboardVolumeSlider, MouseVolumeSlider};
use crate::libs::AudioContext;
use crate::utils::config::use_config;
use crate::utils::constants::{APP_AUTHOR_DISPLAY, APP_NAME_DISPLAY};
use base64::Engine as _;
use dioxus::prelude::*;
use futures_timer::Delay;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

const APP_ICON_BYTES: &[u8] = include_bytes!("../../../assets/heiwa.png");

#[component]
pub fn HomePage(audio_ctx: Arc<AudioContext>) -> Element {
    // Use shared config hook
    let (config, update_config) = use_config();
    let icon_src = use_memo(|| {
        format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(APP_ICON_BYTES)
        )
    });
    let icon_audio_ctx = audio_ctx.clone();
    let icon_pressed = use_signal(|| false);

    // Get current version for display
    let current_version = crate::utils::constants::APP_VERSION;

    // Volume states from config
    let mut volume = use_signal(|| config().volume);
    let mut mouse_volume = use_signal(|| config().mouse_volume);

    // Use atomic counters to track save tasks and cancel old ones
    let save_counter = use_signal(|| Arc::new(AtomicU64::new(0)));
    let mouse_save_counter = use_signal(|| Arc::new(AtomicU64::new(0)));

    // Update audio system volume when the volume control changes (enable_sound is handled by sound_manager)
    let ctx = audio_ctx.clone();
    use_effect(move || {
        ctx.set_volume(volume());
    });

    // Update audio system mouse volume when the mouse volume control changes
    let ctx = audio_ctx.clone();
    use_effect(move || {
        ctx.set_mouse_volume(mouse_volume());
    });

    // Debounce effect for saving keyboard volume config changes
    {
        let update_config = update_config.clone();
        use_effect(move || {
            let current_volume = volume();

            // Increment counter to invalidate previous save tasks
            let current_task_id = save_counter().fetch_add(1, Ordering::SeqCst) + 1;

            let update_config = update_config.clone();
            let save_counter_clone = save_counter();

            spawn(async move {
                // Wait for 500ms
                Delay::new(Duration::from_millis(500)).await;

                // Check if this task is still the latest one
                if save_counter_clone.load(Ordering::SeqCst) == current_task_id {
                    // This is still the latest task, save the config
                    update_config(Box::new(move |config| {
                        config.volume = current_volume;
                    }));
                }
                // If not the latest, this task was "cancelled" by a newer one
            });
        });
    }

    // Debounce effect for saving mouse volume config changes
    {
        let update_config = update_config.clone();
        use_effect(move || {
            let current_mouse_volume = mouse_volume();

            // Increment counter to invalidate previous save tasks
            let current_task_id = mouse_save_counter().fetch_add(1, Ordering::SeqCst) + 1;

            let update_config = update_config.clone();
            let mouse_save_counter_clone = mouse_save_counter();

            spawn(async move {
                // Wait for 500ms
                Delay::new(Duration::from_millis(500)).await;

                // Check if this task is still the latest one
                if mouse_save_counter_clone.load(Ordering::SeqCst) == current_task_id {
                    // This is still the latest task, save the config
                    update_config(Box::new(move |config| {
                        config.mouse_volume = current_mouse_volume;
                    }));
                }
                // If not the latest, this task was "cancelled" by a newer one
            });
        });
    }

    rsx! {
      div { class: "flex min-h-0 flex-col",
        div {
          class: "shrink-0",
          style: "width: 100%; max-width: 980px; margin: 0 auto; padding: 0.5rem 0.75rem 0.25rem;",
          div { class: "space-y-3",
          div {
            // Heiwa logo with animated press effect
            Logo {}
          }
          // Main content for home page
          div {
            class: "grid gap-3 items-start",
            style: "grid-template-columns: repeat(2, minmax(0, 1fr));",
            div {
              class: "space-y-1.5 rounded-box bg-base-200/45",
              style: "padding: 0.65rem;",
              KeyboardSoundpackSelector {}
              KeyboardVolumeSlider {
                volume,
                on_change: move |new_volume: f32| {
                    volume.set(new_volume);
                },
              }
            }
            div {
              class: "space-y-1.5 rounded-box bg-base-200/45",
              style: "padding: 0.65rem;",
              // Mouse soundpack selector and volume control
              MouseSoundpackSelector {}
              MouseVolumeSlider {
                volume: mouse_volume,
                on_change: move |new_mouse_volume: f32| {
                    mouse_volume.set(new_mouse_volume);
                },
              }
            }
          }
          div { class: "flex justify-center pt-1",
            button {
              class: "cursor-pointer rounded-box",
              style: format!(
                  "padding: 4px; transform: scale({}); transition: transform 120ms ease-out;",
                  if icon_pressed() { "0.9" } else { "1" },
              ),
              title: "Click to preview selected soundpacks",
              onclick: {
                let icon_audio_ctx = icon_audio_ctx.clone();
                let mut icon_pressed = icon_pressed;
                move |_| {
                    icon_pressed.set(true);
                    let current_config = config();

                    // Preview keyboard soundpack if enabled
                    if current_config.enable_sound && current_config.enable_keyboard_sound {
                        icon_audio_ctx.play_key_event_sound("Space", true);
                        icon_audio_ctx.play_key_event_sound("Space", false);
                    }

                    // Preview mouse soundpack if enabled
                    if current_config.enable_sound && current_config.enable_mouse_sound {
                        icon_audio_ctx.play_mouse_event_sound("MouseLeft", true);
                        icon_audio_ctx.play_mouse_event_sound("MouseLeft", false);
                    }

                    let mut icon_pressed_reset = icon_pressed;
                    spawn(async move {
                        Delay::new(Duration::from_millis(120)).await;
                        icon_pressed_reset.set(false);
                    });
                }
              },
              img {
                class: "object-contain",
                style: "width: 82px; height: 82px;",
                src: "{icon_src()}",
                alt: "Heiwa icon",
              }
            }
          }
        }
        }
        div {
          class: "text-center space-y-1",
          style: "padding: 0.35rem 0.75rem 0.25rem;",
          // Version
          div { class: "text-sm text-base-content/70 font-semibold",
            "{APP_NAME_DISPLAY} (v{current_version})"
          }
          // Footer with credits
          div { class: "text-xs text-base-content/60",
            span { "Made " }
            // Heart { class: "inline w-3.5 h-3.5 -mt-1 text-error/70 fill-error/30" }
            span { " by {APP_AUTHOR_DISPLAY}" }
          }
        }
      }
    }
}
