use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+CollisionPairFlags")]
cordl_type! {
    #[il2cpp("UnityEngine", "CollisionPairFlags")]
    enum CollisionPairFlags: u16 {
        ActorPairHasFirstTouch = 4u16,
        ActorPairLostTouch = 8u16,
        InternalContactsAreFlipped = 32u16,
        InternalHasImpulses = 16u16,
        RemovedOtherShape = 2u16,
        RemovedShape = 1u16,
    }
}
