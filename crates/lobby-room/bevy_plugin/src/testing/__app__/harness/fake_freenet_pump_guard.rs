use derive_more::Deref;
use tokio::task::JoinHandle;

#[derive(Deref)]
pub struct FakeFreenetPumpGuard(JoinHandle<()>);

impl FakeFreenetPumpGuard {
    #[must_use]
    pub const fn new(handle: JoinHandle<()>) -> Self {
        Self(handle)
    }
}

#[rustfmt::skip]
impl Drop for FakeFreenetPumpGuard {
    fn drop(&mut self) { (*self).abort(); }
}

#[cfg(test)]
mod tests {
    use super::FakeFreenetPumpGuard;

    #[tokio::test]
    async fn test_usage() {
        let handle = tokio::spawn(async {});
        let guard = FakeFreenetPumpGuard::new(handle);
        assert!(!guard.is_finished());
    }
}
