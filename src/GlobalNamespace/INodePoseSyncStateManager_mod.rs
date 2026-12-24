use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_INodePoseSyncStateManager")]
cordl_type! {
    #[il2cpp("", "INodePoseSyncStateManager", feature = "INodePoseSyncStateManager")]
    interface INodePoseSyncStateManager, contract = INodePoseSyncStateManager_Methods {
        implements {
            crate::GlobalNamespace::INodePoseSyncStateManager_5<crate::GlobalNamespace::NodePoseSyncState, crate::GlobalNamespace::NodePoseSyncState_NodePose, crate::GlobalNamespace::PoseSerializable, __il::Gc<crate::GlobalNamespace::NodePoseSyncStateNetSerializable>, __il::Gc<crate::GlobalNamespace::NodePoseSyncStateDeltaNetSerializable>>,
        }
    }
}
