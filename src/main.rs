use std::process::ExitCode;

// mimalloc is faster than the system allocator for a server's many small, short-lived allocations.
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> ExitCode {
    app::app::configure().run()
}
