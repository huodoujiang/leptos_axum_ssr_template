use crate::{
    GlobalState,
    core_config::{NAV_ITEMS, NAV_TITLE},
    home::HomeComponent,
};
use leptos::prelude::*;
use leptos_router::{
    components::{Route, Router, Routes},
    path,
};

#[component]
pub fn LayoutNavbar() -> impl IntoView {
    let state = expect_context::<RwSignal<GlobalState>>();
    let (is_vertical, _is_vertical_set) = create_slice(
        state,
        |state| state.nav_is_vertical,
        |state, v| state.nav_is_vertical = v,
    );

    view! {
        <Show when=move || is_vertical.get() fallback=|| view! { <HorizontalNav /> }>
            <VerticalNav></VerticalNav>
        </Show>
    }
}

#[component]
fn HorizontalNav() -> impl IntoView {
    view! {
        <nav class="shadow w-full h-(--core-horizontal-nav-height) bg-(--color-primary) px-2.5 flex items-center gap-2 text-(--core-nav-color)">
            <img class="logo" src="./assets/logo.png" alt="logo" />
            <span class="font-bold">{NAV_TITLE}</span>
            <ul class="menu menu-horizontal rounded-box gap-2">
                {NAV_ITEMS
                    .iter()
                    .map(|item| {
                        view! {
                            <li>
                                <a
                                    href=item.path
                                    class="flex items-center gap-1.5 rounded-lg px-2 py-1 "
                                >
                                    {item.icon.render()}
                                    <span>{item.label}</span>
                                </a>
                            </li>
                        }
                    })
                    .collect::<Vec<_>>()}
            </ul>
        </nav>
    }
}

#[component]
fn VerticalNav() -> impl IntoView {
    view! {
        <nav class="w-(--core-vertical-nav-width) h-full flex gap-1 flex-col items-center text-(--core-nav-color)">
            <div class="shadow h-[35px] w-full rounded-box bg-(--color-primary) flex justify-start items-center p-1.5 gap-1.5">
                <img src="./assets/menu.svg" alt="menu" class="h-7 w-7" />
                菜单栏
            </div>
            <ul class="shadow w-full flex-1 menu menu-vertical rounded-box gap-2 bg-(--color-primary)">
                {NAV_ITEMS
                    .iter()
                    .map(|item| {
                        view! {
                            <li>
                                <a
                                    href=item.path
                                    class="flex items-center gap-1.5 rounded-lg px-2 py-1 "
                                >
                                    {item.icon.render()}
                                    <span>{item.label}</span>
                                </a>
                            </li>
                        }
                    })
                    .collect::<Vec<_>>()}
            </ul>
        </nav>
    }
}

#[component]
pub fn LayoutRouter() -> impl IntoView {
    view! {
        <div class="card shadow h-full bg-white">
            <Router>
                <Routes fallback=|| view! { <p class="text-red-500">404 - 页面不存在</p> }>
                    <Route path=path!("/") view=HomeComponent />
                    <Route path=path!("/stats") view=|| view! { <p>数据统计页</p> } />
                    <Route path=path!("/settings") view=|| view! { <p>设置页</p> } />
                </Routes>
            </Router>
        </div>
    }
}
