use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ScoreSyncStateManager")]
cordl_type! {
    #[il2cpp("", "ScoreSyncStateManager", feature = "ScoreSyncStateManager")]
    class ScoreSyncStateManager: crate::GlobalNamespace::MultiplayerSyncStateManager_5<crate::GlobalNamespace::StandardScoreSyncState, crate::GlobalNamespace::StandardScoreSyncState_Score, i32, __il::Gc<crate::GlobalNamespace::StandardScoreSyncStateNetSerializable>, __il::Gc<crate::GlobalNamespace::StandardScoreSyncStateDeltaNetSerializable>>, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IScoreSyncStateManager,
            crate::GlobalNamespace::IScoreSyncStateManager_5<crate::GlobalNamespace::StandardScoreSyncState, crate::GlobalNamespace::StandardScoreSyncState_Score, i32, __il::Gc<crate::GlobalNamespace::StandardScoreSyncStateNetSerializable>, __il::Gc<crate::GlobalNamespace::StandardScoreSyncStateDeltaNetSerializable>>,
        }
        methods {
            virtual(15) fn Interpolate(prev: i32, prevTime: i64, curr: i32, currTime: i64, _cordl_time: i64) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(14) fn get_deltaMessageType() -> crate::GlobalNamespace::NetworkMessageType;
            virtual(12) fn get_deltaSerializablePool() -> __il::Gc<crate::GlobalNamespace::IPacketPool_1<__il::Gc<crate::GlobalNamespace::StandardScoreSyncStateDeltaNetSerializable>>>;
            virtual(7) fn get_deltaUpdateFrequencyMs() -> i64;
            virtual(8) fn get_fullStateUpdateFrequencyMs() -> i64;
            virtual(9) fn get_localBufferSize() -> i32;
            virtual(13) fn get_messageType() -> crate::GlobalNamespace::NetworkMessageType;
            virtual(10) fn get_remoteBufferSize() -> i32;
            virtual(11) fn get_serializablePool() -> __il::Gc<crate::GlobalNamespace::IPacketPool_1<__il::Gc<crate::GlobalNamespace::StandardScoreSyncStateNetSerializable>>>;
        }
    }
}
