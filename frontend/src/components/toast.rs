use leptos::prelude::*;
use leptos::task::spawn_local;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

#[derive(Clone, PartialEq, Debug)]
pub enum ToastType {
    Success,
    Error,
    Info,
    Warning,
}

impl ToastType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Error => "error",
            Self::Info => "info",
            Self::Warning => "warning",
        }
    }
    pub fn to_icon(&self) -> &'static str {
        match self {
            ToastType::Info => "ℹ️",
            ToastType::Success => "✅",
            ToastType::Warning => "⚠️",
            ToastType::Error => "❌",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct ToastItem {
    pub id: u64,
    pub message: String,
    pub toast_type: ToastType,
    pub duration: Duration,
}

pub type ToastStore = RwSignal<Vec<ToastItem>>;

static TOAST_ID_COUNTER: AtomicU64 = AtomicU64::new(1);

pub fn provide_toast_context() -> ToastStore {
    let store = RwSignal::new(Vec::new());
    provide_context(store);
    store
}

fn use_toast_store() -> ToastStore {
    use_context().expect("toast上下文未找到!请确保在根组件调用了provide_toast_context()")
}

fn push_toast(message: impl Into<String>, toast_type: ToastType, duration: Option<Duration>) {
    let store = use_toast_store();
    let id = TOAST_ID_COUNTER.fetch_add(1, Ordering::Relaxed);
    let toast = ToastItem {
        id,
        message: message.into(),
        toast_type,
        duration: duration.unwrap_or(Duration::from_secs(3)),
    };
    store.update(|v| v.push(toast));
}

pub fn toast_success(msg: impl Into<String>, duration: Option<Duration>) {
    push_toast(msg, ToastType::Success, duration)
}
pub fn toast_error(msg: impl Into<String>, duration: Option<Duration>) {
    push_toast(msg, ToastType::Error, duration)
}
pub fn toast_info(msg: impl Into<String>, duration: Option<Duration>) {
    push_toast(msg, ToastType::Info, duration)
}
pub fn toast_warning(msg: impl Into<String>, duration: Option<Duration>) {
    push_toast(msg, ToastType::Warning, duration)
}
#[component]
pub fn ToastContainer() -> impl IntoView {
    let store = use_toast_store();

    view! {
        <style>
            {r#"
            .toast-container {
            position: fixed;
            bottom: 2rem;
            left: 2rem;
            display: flex;
            flex-direction: column;
            gap: 0.75rem;
            z-index: 9999;
            width: min(100%, 380px);
            pointer-events: none;
            }
            .toast {
            color:white;
            pointer-events: auto;
            position: relative;
            display: flex;
            flex-direction:row;
            align-items: center;
            justify-content: space-between;
            gap: 0.75rem;
            padding: 0.35rem 0.7rem;
            border-radius: 0.5rem;
            background: #ffffff;
            box-shadow: rgba(14, 30, 37, 0.12) 0px 2px 4px 0px, rgba(14, 30, 37, 0.32) 0px 2px 16px 0px;
            animation: toast-slide-left-in 0.3s cubic-bezier(0.2, 0.8, 0.2, 1) forwards;
            will-change: transform, opacity;
            }
            .toast.toast-success { background:var(--color-success); }
            .toast.toast-error   { background:var(--color-error); }
            .toast.toast-info    { background:var(--color-info); }
            .toast.toast-warning { background:var(--color-warning); }
            .toast-msg { flex: 1; word-break: break-word; }
            .toast-close {
            background: transparent;
            border: none;
            cursor: pointer;
            font-size: 1.2rem;
            line-height: 1;
            padding: 0 0.25rem;
            opacity: 0.6;
            transition: opacity 0.2s;
            }
            .toast-close:hover { opacity: 1; }
            
            @keyframes toast-slide-left-in {
            from { opacity: 0; transform: translateX(-30px); }
            to   { opacity: 1; transform: translateX(0); }
            }
            "#}
        </style>
        <div class="toast-container">
            <For
                each=move || store.get()
                key=|t| t.id
                children=move |toast| {
                    let id = toast.id;
                    let store = store.clone();
                    spawn_local(async move {
                        set_timeout(
                            move || {
                                store.update(|v| v.retain(|t| t.id != id));
                            },
                            toast.duration,
                        );
                    });

                    view! {
                        <div class=format!("toast toast-{}", toast.toast_type.as_str())>
                            <div class="toast-msg">
                                <span class="mr-1">{toast.toast_type.to_icon()}</span>
                                <span>{toast.message}</span>
                            </div>

                            <button
                                class="toast-close"
                                on:click=move |_| {
                                    store.update(|v| v.retain(|t| t.id != id));
                                }
                            >
                                x
                            </button>
                        </div>
                    }
                }
            />
        </div>
    }
}
