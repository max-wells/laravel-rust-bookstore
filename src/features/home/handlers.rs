use laravel::inertia::{self, Page, props};

/// The one page guests may see. The books themselves stay behind the login.
pub async fn show() -> Page {
    inertia::render("home", props! {})
}
