use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandardScoreSyncStateNetSerializable")]
cordl_type! {
    #[il2cpp("", "StandardScoreSyncStateNetSerializable", feature = "StandardScoreSyncStateNetSerializable")]
    class StandardScoreSyncStateNetSerializable: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IPoolablePacket,
            crate::GlobalNamespace::ISyncStateSerializable_1<crate::GlobalNamespace::StandardScoreSyncState>,
            crate::LiteNetLib::Utils::INetSerializable,
        }
        fields {
            pub _state: crate::GlobalNamespace::StandardScoreSyncState,
            pub _id_k__BackingField: crate::GlobalNamespace::SyncStateId,
            pub _time_k__BackingField: i64,
        }
        methods {
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            ctor fn New();
            inst fn Release();
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
            inst fn get_id() -> crate::GlobalNamespace::SyncStateId;
            static fn get_pool() -> __il::Gc<crate::GlobalNamespace::PacketPool_1<__il::Gc<crate::GlobalNamespace::StandardScoreSyncStateNetSerializable>>>;
            inst fn get_state() -> crate::GlobalNamespace::StandardScoreSyncState;
            inst fn get_time() -> i64;
            inst fn set_id(value: crate::GlobalNamespace::SyncStateId);
            inst fn set_state(value: crate::GlobalNamespace::StandardScoreSyncState);
            inst fn set_time(value: i64);
        }
    }
}
