use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandardScoreSyncStateDeltaNetSerializable")]
cordl_type! {
    #[il2cpp("", "StandardScoreSyncStateDeltaNetSerializable", feature = "StandardScoreSyncStateDeltaNetSerializable")]
    class StandardScoreSyncStateDeltaNetSerializable: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IPoolablePacket,
            crate::GlobalNamespace::ISyncStateDeltaSerializable_1<crate::GlobalNamespace::StandardScoreSyncState>,
            crate::LiteNetLib::Utils::INetSerializable,
        }
        fields {
            pub _delta: crate::GlobalNamespace::StandardScoreSyncState,
            pub _baseId_k__BackingField: crate::GlobalNamespace::SyncStateId,
            pub _timeOffsetMs_k__BackingField: i32,
        }
        methods {
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            ctor fn New();
            inst fn Release();
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
            inst fn get_baseId() -> crate::GlobalNamespace::SyncStateId;
            inst fn get_delta() -> crate::GlobalNamespace::StandardScoreSyncState;
            static fn get_pool() -> __il::Gc<crate::GlobalNamespace::IPacketPool_1<__il::Gc<crate::GlobalNamespace::StandardScoreSyncStateDeltaNetSerializable>>>;
            inst fn get_timeOffsetMs() -> i32;
            inst fn set_baseId(value: crate::GlobalNamespace::SyncStateId);
            inst fn set_delta(value: crate::GlobalNamespace::StandardScoreSyncState);
            inst fn set_timeOffsetMs(value: i32);
        }
    }
}
