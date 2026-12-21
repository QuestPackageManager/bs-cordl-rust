use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerConnectedPacket")]
cordl_type! {
    #[il2cpp("", "PlayerConnectedPacket", feature = "PlayerConnectedPacket")]
    class PlayerConnectedPacket: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IPoolablePacket,
            crate::LiteNetLib::Utils::INetSerializable,
        }
        fields {
            pub remoteConnectionId: u8,
            pub userId: __il::Gc<__il::Il2CppString>,
            pub userName: __il::Gc<__il::Il2CppString>,
            pub isConnectionOwner: bool,
            pub compatibilityVersion: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Init(connectionId: u8, userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, isConnectionOwner: bool, compatibilityVersion: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::PlayerConnectedPacket>;
            ctor fn New();
            inst fn Release();
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
            static fn get_pool() -> __il::Gc<crate::GlobalNamespace::PacketPool_1<__il::Gc<crate::GlobalNamespace::PlayerConnectedPacket>>>;
        }
    }
}
