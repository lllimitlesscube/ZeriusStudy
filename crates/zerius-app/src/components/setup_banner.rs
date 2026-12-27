use dioxus::prelude::*;

use crate::components::icons::IconAlert;

#[component]
pub fn SetupBanner() -> Element {
    rsx! {
        div { class: "alert alert-warning",
            IconAlert { size: 16 }
            div { class: "alert-body",
                strong { "Supabase not configured yet. " }
                "Copy "
                code { ".env.example" }
                " to "
                code { ".env" }
                " with "
                code { "SUPABASE_URL" }
                ", "
                code { "SUPABASE_ANON_KEY" }
                ", and "
                code { "SHARE_BASE_URL" }
                ", then run the SQL migrations in "
                code { "supabase/migrations/" }
                " before signing in."
            }
        }
    }
}
