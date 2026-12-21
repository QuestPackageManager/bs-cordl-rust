use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerSortOrderPacket")]
cordl_type! {
    #[il2cpp("", "PlayerSortOrderPacket", feature = "PlayerSortOrderPacket")]
    class PlayerSortOrderPacket: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IPoolablePacket,
            crate::LiteNetLib::Utils::INetSerializable,
        }
        fields {
            pub userId: __il::Gc<__il::Il2CppString>,
            pub sortIndex: i32,
        }
        methods {
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Init(userId: __il::Gc<__il::Il2CppString>, sortIndex: i32) -> __il::Gc<crate::GlobalNamespace::PlayerSortOrderPacket>;
            ctor fn New();
            inst fn Release();
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
            static fn get_pool() -> __il::Gc<crate::GlobalNamespace::PacketPool_1<__il::Gc<crate::GlobalNamespace::PlayerSortOrderPacket>>>;
        }
    }
}
