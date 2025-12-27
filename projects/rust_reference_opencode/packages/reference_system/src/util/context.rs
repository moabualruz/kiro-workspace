use std::cell::RefCell;
use std::collections::HashMap;
use std::thread_local;

thread_local! {
    static CONTEXT_STACK: RefCell<HashMap<String, Vec<serde_json::Value>>> = RefCell::new(HashMap::new());
}

#[derive(Debug)]
pub struct NotFound {
    pub name: String,
}

impl std::fmt::Display for NotFound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "No context found for {}", self.name)
    }
}

impl std::error::Error for NotFound {}

pub struct Context<T> {
    name: String,
    _phantom: std::marker::PhantomData<T>,
}

impl<T> Context<T>
where
    T: serde::Serialize + serde::de::DeserializeOwned + Clone,
{
    pub fn create(name: &str) -> Self {
        Context {
            name: name.to_string(),
            _phantom: std::marker::PhantomData,
        }
    }

    pub fn use_context(&self) -> Result<T, Box<dyn std::error::Error + Send + Sync>> {
        CONTEXT_STACK.with(|stack| {
            let stack = stack.borrow();
            if let Some(context_stack) = stack.get(&self.name) {
                if let Some(top) = context_stack.last() {
                    Ok(serde_json::from_value(top.clone())?)
                } else {
                    Err(NotFound { name: self.name.clone() }.into())
                }
            } else {
                Err(NotFound { name: self.name.clone() }.into())
            }
        })
    }

    pub async fn provide<F, R>(&self, value: &T, f: F) -> Result<R, Box<dyn std::error::Error + Send + Sync>>
    where
        F: std::future::Future<Output = Result<R, Box<dyn std::error::Error + Send + Sync>>>,
    {
        CONTEXT_STACK.with(|stack| {
            let mut stack = stack.borrow_mut();
            let context_stack = stack.entry(self.name.clone()).or_insert_with(Vec::new);
            let value_json = serde_json::to_value(value)?;
            context_stack.push(value_json);
        });

        let result = f.await;

        CONTEXT_STACK.with(|stack| {
            let mut stack = stack.borrow_mut();
            if let Some(context_stack) = stack.get_mut(&self.name) {
                context_stack.pop();
            }
        });

        result
    }
}
