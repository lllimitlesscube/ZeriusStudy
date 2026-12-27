use dioxus::prelude::*;

use crate::components::AppShell;
use crate::pages::{
    AccountPage, AuthMode, AuthPage, ShareManagePage, SharedViewPage, SubjectDetailPage,
    SubjectsPage, TimetablePage,
};

#[derive(Debug, Clone, Routable, PartialEq)]
pub enum Route {
    #[route("/login")]
    Login {},

    #[route("/register")]
    Register {},

    #[route("/s/:token")]
    SharedView { token: String },

    #[layout(AppShell)]
    #[route("/")]
    Home {},

    #[route("/timetable")]
    Timetable {},

    #[route("/subjects")]
    Subjects {},

    #[route("/subjects/:id")]
    SubjectDetail { id: String },

    #[route("/share")]
    ShareManage {},

    #[route("/account")]
    Account {},
}

#[component]
fn Login() -> Element {
    rsx! { AuthPage { mode: AuthMode::Login } }
}

#[component]
fn Register() -> Element {
    rsx! { AuthPage { mode: AuthMode::Register } }
}

#[component]
fn SharedView(token: String) -> Element {
    rsx! { SharedViewPage { token } }
}

#[component]
fn Home() -> Element {
    rsx! { TimetablePage {} }
}

#[component]
fn Timetable() -> Element {
    rsx! { TimetablePage {} }
}

#[component]
fn Subjects() -> Element {
    rsx! { SubjectsPage {} }
}

#[component]
fn SubjectDetail(id: String) -> Element {
    rsx! { SubjectDetailPage { subject_id: id } }
}

#[component]
fn ShareManage() -> Element {
    rsx! { ShareManagePage {} }
}

#[component]
fn Account() -> Element {
    rsx! { AccountPage {} }
}
