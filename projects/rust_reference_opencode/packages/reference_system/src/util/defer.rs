use std::future::Future;
use std::pin::Pin;

pub struct Defer<F> {
    func: F,
}

impl<F> Defer<F>
where
    F: FnOnce() + Send + 'static,
{
    pub fn new(func: F) -> Self {
        Defer { func }
    }
}

impl<F> Drop for Defer<F>
where
    F: FnOnce() + Send + 'static,
{
    fn drop(&mut self) {
        (self.func)();
    }
}

pub async fn defer<F, Fut>(func: F) -> Defer<F>
where
    F: FnOnce() -> Pin<Box<dyn Future<Output = ()> + Send + 'static>> + Send + 'static,
{
    Defer::new(func)
}

pub fn defer_sync<F>(func: F) -> Defer<F>
where
    F: FnOnce() + Send + 'static,
{
    Defer::new(func)
}
