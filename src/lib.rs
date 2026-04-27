pub mod components;
pub mod core_config;
pub mod home;
pub mod routes;

#[derive(Clone, Debug, Default)]
pub struct GlobalState {
    pub nav_is_vertical: bool,
}
