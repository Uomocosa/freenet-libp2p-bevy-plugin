use crate::testing;

pub fn schedule_routed_events(
    router: &testing::Router,
    routed_events: Vec<testing::RoutedEvent>,
) -> Vec<(u64, testing::RoutedEvent)> {
    routed_events
        .into_iter()
        .filter_map(|routed| {
            let Some(sender) = testing::Router::sender(&routed.event) else {
                return Some((0, routed));
            };
            let link = router.links.link(sender, &routed.to);
            if link.is_partitioned {
                return None;
            }
            Some((u64::from(link.latency_steps), routed))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::schedule_routed_events;
    use crate::identity;
    use crate::p2p;
    use crate::testing;

    #[test]
    fn test_usage() {
        let mut sim = testing::Router::new(identity::GameId::from("game"));
        let publisher = testing::registered_peer(&mut sim.router, "a");
        let subscriber = testing::registered_peer(&mut sim.router, "b");
        let _ = testing::dial(&mut sim.router, &publisher, &subscriber);
        let _ = testing::subscribe(&mut sim.router, &subscriber, "news");
        let routed = sim.router.route(
            &publisher,
            p2p::Libp2pCommand::Publish {
                topic: identity::Topic::from("news"),
                data: vec![1],
            },
        );
        let scheduled = schedule_routed_events(&sim, routed);
        assert_eq!(scheduled.len(), 1);
        assert_eq!(scheduled.first().map(|(offset, _)| *offset), Some(0));
    }
}
