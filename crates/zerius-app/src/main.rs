mod components;
mod pages;
mod platform;
mod routes;
mod state;

use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use zerius_supabase::{SupabaseClient, SupabaseConfig};

use crate::components::CustomizeDrawer;
use crate::routes::Route;
use crate::state::AppState;

const MAIN_CSS: Asset = asset!("/assets/main.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    #[cfg_attr(not(target_arch = "wasm32"), allow(unused_mut))]
    let mut state = AppState::init();
    provide_context(state);

    use_effect(move || {
        spawn(async move {
            // Apply saved appearance & layout preferences immediately so every route
            // (including /login and /s/:token) renders in the user's chosen style.
            let saved_prefs = platform::load_ui_prefs().await;
            platform::apply_ui_prefs(&saved_prefs);
            state.prefs.set(saved_prefs);

            // On the Web build, automatically adopt the browser origin for generated share links
            // when SHARE_BASE_URL wasn't explicitly overridden at compile time.
            #[cfg(target_arch = "wasm32")]
            if let Some(origin) = platform::detect_browser_origin().await {
                let updated = SupabaseConfig::from_compile_env().with_runtime_share_base(Some(origin));
                if let Ok(new_client) = SupabaseClient::new(updated) {
                    state.client.set(new_client);
                }
            }

            if let Some(saved) = platform::load_session().await {
                let client = state.client.read().clone();
                if client.is_configured() {
                    let now = chrono::Utc::now().timestamp();
                    if saved.needs_refresh(now) {
                        match client.refresh_session(&saved.refresh_token).await {
                            Ok(fresh) => {
                                state.apply_session(fresh);
                                state.reload_all().await;
                            }
                            Err(_) => {
                                state.clear_local_session();
                            }
                        }
                    } else {
                        state.session.set(Some(saved));
                        state.reload_all().await;
                    }
                }
            }

            state.auth_booted.set(true);
        });
    });

    rsx! {
        document::Stylesheet { href: MAIN_CSS }
        Router::<Route> {}
        CustomizeDrawer {}
    }
}
