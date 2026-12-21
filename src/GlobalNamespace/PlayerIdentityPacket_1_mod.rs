use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerIdentityPacket_1")]
cordl_type! {
    #[il2cpp("", "PlayerIdentityPacket`1", feature = "PlayerIdentityPacket_1")]
    class PlayerIdentityPacket_1<TGameSpecificIdentityData>: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IPoolablePacket,
            crate::LiteNetLib::Utils::INetSerializable,
        }
        fields {
            pub playerState: crate::GlobalNamespace::PlayerStateHash,
            pub random: __il::Gc<crate::GlobalNamespace::ByteArrayNetSerializable>,
            pub publicEncryptionKey: __il::Gc<crate::GlobalNamespace::ByteArrayNetSerializable>,
            pub gameSpecificData: TGameSpecificIdentityData,
        }
        methods {
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Init(states: crate::GlobalNamespace::PlayerStateHash, random: __il::Gc<__il::Il2CppArray<u8>>, publicEncryptionKey: __il::Gc<__il::Il2CppArray<u8>>, gameSpecificData: TGameSpecificIdentityData) -> __il::Gc<crate::GlobalNamespace::PlayerIdentityPacket_1<TGameSpecificIdentityData>>;
            ctor fn New();
            inst fn Release();
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
            static fn get_pool() -> __il::Gc<crate::GlobalNamespace::PacketPool_1<__il::Gc<crate::GlobalNamespace::PlayerIdentityPacket_1<TGameSpecificIdentityData>>>>;
        }
    }
}
