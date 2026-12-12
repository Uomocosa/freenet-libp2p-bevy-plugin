use crate::replica_sync;
use vocabulary;

pub trait ReplicatedState:
    Default + bevy_ecs::resource::Resource<Mutability = bevy_ecs::component::Mutable>
{
    type Op: vocabulary::GamePayload;
    type Snapshot: vocabulary::GamePayload;

    fn apply(&mut self, meta: replica_sync::OpMeta, op: &Self::Op);
    fn snapshot(&self) -> Self::Snapshot;
    fn merge(&mut self, snapshot: Self::Snapshot);
    fn slice_content_hashes(&self) -> replica_sync::ReplicaSliceContentHashes;
    fn slice_snapshot(&self, index: replica_sync::ReplicaSliceIndex) -> Self::Snapshot;
}

// no test_usage necessary
