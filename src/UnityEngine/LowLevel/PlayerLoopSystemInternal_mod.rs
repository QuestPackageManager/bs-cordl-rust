use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevel+PlayerLoopSystemInternal")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevel", "PlayerLoopSystemInternal", feature = "UnityEngine+LowLevel+PlayerLoopSystemInternal")]
    struct PlayerLoopSystemInternal {
        fields {
            pub _cordl_type: __il::Gc<crate::System::Type>,
            pub updateDelegate: __il::Gc<crate::UnityEngine::LowLevel::PlayerLoopSystem_UpdateFunction>,
            pub updateFunction: crate::System::IntPtr,
            pub loopConditionFunction: crate::System::IntPtr,
            pub numSubSystems: i32,
        }
    }
}
