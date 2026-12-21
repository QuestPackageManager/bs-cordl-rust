use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerStatePacket")]
cordl_type! {
    #[il2cpp("", "PlayerStatePacket", feature = "PlayerStatePacket")]
    class PlayerStatePacket: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IPoolablePacket,
            crate::LiteNetLib::Utils::INetSerializable,
        }
        fields {
            pub playerState: crate::GlobalNamespace::PlayerStateHash,
        }
        methods {
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Init(states: crate::GlobalNamespace::PlayerStateHash) -> __il::Gc<crate::GlobalNamespace::PlayerStatePacket>;
            ctor fn New();
            inst fn Release();
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
            static fn get_pool() -> __il::Gc<crate::GlobalNamespace::PacketPool_1<__il::Gc<crate::GlobalNamespace::PlayerStatePacket>>>;
        }
    }
}
