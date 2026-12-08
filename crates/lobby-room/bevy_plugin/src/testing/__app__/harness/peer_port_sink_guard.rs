pub struct PeerPortSinkGuard;

#[rustfmt::skip]
impl Drop for PeerPortSinkGuard {
    fn drop(&mut self) { freenet_libp2p_bevy_core::testing::harness::PeerPortSink::set(None); }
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
