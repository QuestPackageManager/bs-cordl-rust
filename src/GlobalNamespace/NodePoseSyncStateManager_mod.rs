use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NodePoseSyncStateManager")]
cordl_type! {
    #[il2cpp("", "NodePoseSyncStateManager", feature = "NodePoseSyncStateManager")]
    class NodePoseSyncStateManager: crate::GlobalNamespace::MultiplayerSyncStateManager_5<crate::GlobalNamespace::NodePoseSyncState, crate::GlobalNamespace::NodePoseSyncState_NodePose, crate::GlobalNamespace::PoseSerializable, __il::Gc<crate::GlobalNamespace::NodePoseSyncStateNetSerializable>, __il::Gc<crate::GlobalNamespace::NodePoseSyncStateDeltaNetSerializable>>, marker = UnityObject {
        implements {
            crate::GlobalNamespace::INodePoseSyncStateManager,
            crate::GlobalNamespace::INodePoseSyncStateManager_5<crate::GlobalNamespace::NodePoseSyncState, crate::GlobalNamespace::NodePoseSyncState_NodePose, crate::GlobalNamespace::PoseSerializable, __il::Gc<crate::GlobalNamespace::NodePoseSyncStateNetSerializable>, __il::Gc<crate::GlobalNamespace::NodePoseSyncStateDeltaNetSerializable>>,
        }
        methods {
            virtual(15) fn Interpolate(prev: crate::GlobalNamespace::PoseSerializable, prevTime: i64, curr: crate::GlobalNamespace::PoseSerializable, currTime: i64, _cordl_time: i64) -> crate::GlobalNamespace::PoseSerializable;
            ctor fn New();
            virtual(16) fn Smooth(a: crate::GlobalNamespace::PoseSerializable, b: crate::GlobalNamespace::PoseSerializable, smooth: f32) -> crate::GlobalNamespace::PoseSerializable;
            inst fn _ctor() = ".ctor";
            virtual(14) fn get_deltaMessageType() -> crate::GlobalNamespace::NetworkMessageType;
            virtual(12) fn get_deltaSerializablePool() -> __il::Gc<crate::GlobalNamespace::IPacketPool_1<__il::Gc<crate::GlobalNamespace::NodePoseSyncStateDeltaNetSerializable>>>;
            virtual(7) fn get_deltaUpdateFrequencyMs() -> i64;
            virtual(8) fn get_fullStateUpdateFrequencyMs() -> i64;
            virtual(9) fn get_localBufferSize() -> i32;
            virtual(13) fn get_messageType() -> crate::GlobalNamespace::NetworkMessageType;
            virtual(10) fn get_remoteBufferSize() -> i32;
            virtual(11) fn get_serializablePool() -> __il::Gc<crate::GlobalNamespace::IPacketPool_1<__il::Gc<crate::GlobalNamespace::NodePoseSyncStateNetSerializable>>>;
        }
    }
}
