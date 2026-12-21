use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerAvatarPacket")]
cordl_type! {
    #[il2cpp("", "PlayerAvatarPacket", feature = "PlayerAvatarPacket")]
    class PlayerAvatarPacket: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IPoolablePacket,
            crate::LiteNetLib::Utils::INetSerializable,
        }
        fields {
            pub playerAvatar: crate::GlobalNamespace::MultiplayerAvatarsData,
        }
        methods {
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Init(avatar: crate::GlobalNamespace::MultiplayerAvatarsData) -> __il::Gc<crate::GlobalNamespace::PlayerAvatarPacket>;
            ctor fn New();
            inst fn Release();
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
            static fn get_pool() -> __il::Gc<crate::GlobalNamespace::PacketPool_1<__il::Gc<crate::GlobalNamespace::PlayerAvatarPacket>>>;
        }
    }
}
