use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IScoreSyncStateManager")]
cordl_type! {
    #[il2cpp("", "IScoreSyncStateManager", feature = "IScoreSyncStateManager")]
    interface IScoreSyncStateManager, contract = IScoreSyncStateManager_Methods {
        implements {
            crate::GlobalNamespace::IScoreSyncStateManager_5<crate::GlobalNamespace::StandardScoreSyncState, crate::GlobalNamespace::StandardScoreSyncState_Score, i32, __il::Gc<crate::GlobalNamespace::StandardScoreSyncStateNetSerializable>, __il::Gc<crate::GlobalNamespace::StandardScoreSyncStateDeltaNetSerializable>>,
        }
    }
}
