use std::sync::Mutex;

pub fn lazy<T, F>(f: F) -> impl Fn() -> T
where
    F: Fn() -> T,
    T: Clone + Send + Sync + 'static,
{
    let state = Mutex::new(None);

    move || {
        let mut state = state.lock().unwrap();
        if let Some(ref value) = *state {
            value.clone()
        } else {
            let value = f();
            *state = Some(value.clone());
            value
        }
    }
}
