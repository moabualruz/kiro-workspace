use tokio::sync::oneshot;

pub struct Signal {
    sender: Option<oneshot::Sender<()>>,
    receiver: Option<oneshot::Receiver<()>>,
}

impl Signal {
    pub fn new() -> Self {
        let (sender, receiver) = oneshot::channel();
        Signal {
            sender: Some(sender),
            receiver: Some(receiver),
        }
    }

    pub async fn trigger(self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if let Some(sender) = self.sender {
            let _ = sender.send(());
        }
        Ok(())
    }

    pub async fn wait(&mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if let Some(receiver) = self.receiver.take() {
            receiver.await?;
        }
        Ok(())
    }
}

pub fn signal() -> Signal {
    Signal::new()
}
