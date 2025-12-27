pub fn iife<T, F>(f: F) -> T
where
    F: FnOnce() -> T,
{
    f()
}
