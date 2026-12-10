pub struct PeerPortSinkGuard;

#[rustfmt::skip]
impl Drop for PeerPortSinkGuard {
    fn drop(&mut self) { leyline_e2e_orchestrator::testing::harness::PeerPortSink::set(None); }
}

#[cfg(test)]
mod tests {
    use super::PeerPortSinkGuard;

    #[test]
    fn test_usage() {
        let guard = PeerPortSinkGuard;
        let () = drop(guard);
    }
}
