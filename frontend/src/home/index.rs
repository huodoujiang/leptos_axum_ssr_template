use std::time::Duration;

use leptos::{logging::log, prelude::*};

use crate::{
    GlobalState,
    components::toast::{toast_error, toast_info, toast_success, toast_warning},
};

#[component]
pub fn HomeComponent() -> impl IntoView {
    let state = expect_context::<RwSignal<GlobalState>>();

    view! {
        <div class="flex justify-center gap-2 flex-wrap items-center h-full">
            <button
                class="btn btn-primary"
                on:click=move |_| {
                    state.update(|v| v.nav_is_vertical = !v.nav_is_vertical);
                    log!("{}",state.get().nav_is_vertical);
                }
            >
                切换导航栏方向
            </button>
            <button
                class="btn btn-success"
                on:click=move |_| {
                    let t = Some(Duration::from_secs(15));
                    toast_info(
                        "89714c8e-1e0a-44b7-9c16-d170b586e71389bc3015-78ab-4f54-8d7f-e8acfd33dd79231ca503-f6df-4510-9641-f8652534be3699844ed8-503e-4c85-b82f-d5b8383f6cf860d8bcae-14e5-4b0c-aaa2-b5cff7e000e99328a01b-3195-4c4e-8d0c-fd2cab22edb4",
                        t,
                    );
                    toast_error(
                        "9c16-d170b586e71389bc3015-78ab-4f54-8d7f-e8acfd33dd79231ca503-f6df-4510-9641-f8652534be3699844ed8-503e-4c85-b82f-d5b8383f6cf860d8bcae",
                        t,
                    );
                    toast_success(
                        "9c16-d170b586e71389bc3015-78ab-4f54-8d7f-e8acfd33dd79231ca503-f6df-4510-9641-f8652534be3699844ed8-503e-4c85-b82f-d5b8383f6cf860d8bcae",
                        t,
                    );
                    toast_warning(
                        "9c16-d170b586e71389bc3015-78ab-4f54-8d7f-e8acfd33dd79231ca503-f6df-4510-9641-f8652534be3699844ed8-503e-4c85-b82f-d5b8383f6cf860d8bcae",
                        t,
                    );
                }
            >
                显示Toast
            </button>
        </div>
    }
}
