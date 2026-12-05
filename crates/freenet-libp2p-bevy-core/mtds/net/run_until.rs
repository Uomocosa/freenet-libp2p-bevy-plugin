use crate::p2p;
use crate::testing;

pub fn run_until<Payload: p2p::traits::Message>(
    net: &mut testing::sim::Net<Payload>,
    max_steps: u64,
    mut done: impl FnMut(&mut testing::sim::Net<Payload>) -> bool,
) -> bool {
    let mut steps = 0;
    loop {
        if done(net) {
            return true;
        }
        if steps >= max_steps {
            return false;
        }
        net.step();
        steps = steps.saturating_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::run_until;
    use crate::identity;
    use crate::testing;

    #[test]
    fn test_usage() {
        let mut net =
            testing::sim::Net::<testing::DummyMessage>::new(identity::GameId::from("game"));
        assert!(!run_until(&mut net, 2, |_| false));
        assert_eq!(net.step, 2);
        assert!(run_until(&mut net, 2, |net| net.step == 4));
    }
}
