mod left_panel;
mod middle_header;
mod panel_button;
mod panel_size;
mod panel_state;
mod resize_handle;
mod right_header;
mod right_panel;
mod workspace;

pub(crate) use middle_header::MiddleHeader;
pub(crate) use panel_button::PanelButton;
pub(crate) use panel_state::{Side, use_panel_state};
pub use workspace::Workspace;

pub(crate) const PAGE: &str = "rounded-t-xl bg-base-100 ring-1 ring-base-300 md:rounded-b-xl";

const SLIDE: &str = "max-md:transition-[translate,visibility] max-md:duration-300 max-md:motion-reduce:transition-none";
