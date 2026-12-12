use vocabulary;

pub trait ReplicatedState:
    Default + bevy_ecs::resource::Resource<Mutability = bevy_ecs::component::Mutable>
{
    type Op: vocabulary::GamePayload;
    type Snapshot: vocabulary::GamePayload;

    fn apply(&mut self, meta: vocabulary::OpMeta, op: &Self::Op);
    fn snapshot(&self) -> Self::Snapshot;
    fn merge(&mut self, snapshot: Self::Snapshot);
    fn slice_content_hashes(&self) -> vocabulary::ReplicaSliceContentHashes;
    fn slice_snapshot(&self, index: vocabulary::ReplicaSliceIndex) -> Self::Snapshot;
}

// no test_usage necessary
