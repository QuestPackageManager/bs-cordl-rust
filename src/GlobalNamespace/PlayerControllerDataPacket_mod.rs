use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerControllerDataPacket")]
cordl_type! {
    #[il2cpp("", "PlayerControllerDataPacket", feature = "PlayerControllerDataPacket")]
    class PlayerControllerDataPacket: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IPoolablePacket,
            crate::LiteNetLib::Utils::INetSerializable,
        }
        fields {
            pub activeHand: crate::GlobalNamespace::MultiplayerActiveHand,
        }
        methods {
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Init(activeHand: crate::GlobalNamespace::MultiplayerActiveHand) -> __il::Gc<crate::GlobalNamespace::PlayerControllerDataPacket>;
            ctor fn New();
            inst fn Release();
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
            static fn get_pool() -> __il::Gc<crate::GlobalNamespace::PacketPool_1<__il::Gc<crate::GlobalNamespace::PlayerControllerDataPacket>>>;
        }
    }
}
