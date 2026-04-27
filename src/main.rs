use frontend::{
    GlobalState,
    components::toast::{ToastContainer, provide_toast_context},
    core_config::{NAV_TITLE, OPEN_VERTICAL_NAV},
    routes::{LayoutNavbar, LayoutRouter},
};
use leptos::prelude::*;
use leptos_meta::provide_meta_context;

#[component]
fn App() -> impl IntoView {
    provide_meta_context();
    provide_toast_context();
    console_error_panic_hook::set_once();
    provide_context(RwSignal::new(GlobalState {
        nav_is_vertical: OPEN_VERTICAL_NAV,
    }));
    let state = expect_context::<RwSignal<GlobalState>>();
    let is_vertical = Memo::new(move |_| state.with(|v| v.nav_is_vertical));

    view! {
        <ToastContainer></ToastContainer>
        <Show when=move || is_vertical.get() fallback=|| view! { <HorizontalLayout /> }>
            <VerticalLayout />
        </Show>
    }
}

#[component]
fn HorizontalLayout() -> impl IntoView {
    view! {
        <div class="flex h-screen flex-col items-center">
            <LayoutNavbar></LayoutNavbar>
            <main class="shadow w-full flex-1 h-full p-1.5">
                <LayoutRouter></LayoutRouter>
            </main>
        </div>
    }
}

#[component]
fn VerticalLayout() -> impl IntoView {
    view! {
        <div class="flex h-screen flex-col justify-center items-center ">
            <nav class="shadow w-full h-(--core-horizontal-nav-height) bg-(--color-primary) px-2.5 flex items-center gap-2 text-(--core-nav-color)">
                <img class="logo" src="./assets/logo.png" alt="logo" />
                <span class="font-bold">{NAV_TITLE}</span>
            </nav>
            <div class="flex flex-1 h-full w-full gap-1.5 p-1.5 justify-center items-center">
                <LayoutNavbar></LayoutNavbar>
                <main class="w-full flex-1 h-full ">
                    <LayoutRouter></LayoutRouter>
                </main>
            </div>
        </div>
    }
}

fn main() {
    mount_to_body(App);
}
