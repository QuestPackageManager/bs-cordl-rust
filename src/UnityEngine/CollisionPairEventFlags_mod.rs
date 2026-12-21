use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+CollisionPairEventFlags")]
cordl_type! {
    #[il2cpp("UnityEngine", "CollisionPairEventFlags")]
    enum CollisionPairEventFlags: u16 {
        ContactDefault = 1025u16,
        ContactEventPose = 16384u16,
        DetectCCDContact = 2048u16,
        DetectDiscreteContact = 1024u16,
        ModifyContacts = 2u16,
        NextFree = 32768u16,
        NotifyContactPoint = 512u16,
        NotifyThresholdForceFound = 64u16,
        NotifyThresholdForceLost = 256u16,
        NotifyThresholdForcePersists = 128u16,
        NotifyTouchCCD = 32u16,
        NotifyTouchFound = 4u16,
        NotifyTouchLost = 16u16,
        NotifyTouchPersists = 8u16,
        PostSolverVelocity = 8192u16,
        PreSolverVelocity = 4096u16,
        SolveContacts = 1u16,
        TriggerDefault = 1044u16,
    }
}
