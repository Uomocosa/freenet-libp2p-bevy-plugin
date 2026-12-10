use std::sync::{Mutex, OnceLock};

static PEER_PORT_SINK: OnceLock<Mutex<Option<tokio::sync::mpsc::UnboundedSender<u16>>>> =
    OnceLock::new();

pub struct PeerPortSink;

impl PeerPortSink {
    pub fn set(sender: Option<tokio::sync::mpsc::UnboundedSender<u16>>) {
        if let Ok(mut guard) = Self::sink().lock() {
            *guard = sender;
        }
    }

    pub fn publish(port: u16) {
        if let Ok(guard) = Self::sink().lock()
            && let Some(sender) = guard.as_ref()
        {
            let _ = sender.send(port);
        }
    }
}

#[rustfmt::skip]
impl PeerPortSink {
    pub(crate) fn sink() -> &'static Mutex<Option<tokio::sync::mpsc::UnboundedSender<u16>>> {
        PEER_PORT_SINK.get_or_init(|| Mutex::new(None))
    }
}

#[cfg(test)]
mod tests {
    use super::PeerPortSink;

    #[test]
    fn test_usage() {
        PeerPortSink::publish(1234);
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        PeerPortSink::set(Some(tx));
        PeerPortSink::publish(4321);
        assert_eq!(rx.try_recv().ok(), Some(4321));
        PeerPortSink::set(None);
    }
}
