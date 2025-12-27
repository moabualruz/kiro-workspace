pub async fn iife<F, T>(f: F) -> T
where
    F: FnOnce() -> T,
{
    f()
}
