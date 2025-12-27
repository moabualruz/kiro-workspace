use std::cell::RefCell;

pub struct Lazy<T, F> {
    initializer: RefCell<Option<F>>,
    value: RefCell<Option<T>>,
}

impl<T, F> Lazy<T, F>
where
    F: FnOnce() -> T,
{
    pub fn new(initializer: F) -> Self {
        Self {
            initializer: RefCell::new(Some(initializer)),
            value: RefCell::new(None),
        }
    }

    pub fn get(&self) -> &T {
        if self.value.borrow().is_none() {
            let initializer = self.initializer.borrow_mut().take().unwrap();
            let value = initializer();
            *self.value.borrow_mut() = Some(value);
        }
        self.value.borrow().as_ref().unwrap()
    }
}

pub fn lazy<T, F>(f: F) -> Lazy<T, F>
where
    F: FnOnce() -> T,
{
    Lazy::new(f)
}
