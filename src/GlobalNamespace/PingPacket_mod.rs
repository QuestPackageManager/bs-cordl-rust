use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PingPacket")]
cordl_type! {
    #[il2cpp("", "PingPacket", feature = "PingPacket")]
    class PingPacket: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IPoolablePacket,
            crate::LiteNetLib::Utils::INetSerializable,
        }
        fields {
            pub pingTime: i64,
        }
        methods {
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Init(pingTime: i64) -> __il::Gc<crate::GlobalNamespace::PingPacket>;
            ctor fn New();
            inst fn Release();
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
            static fn get_pool() -> __il::Gc<crate::GlobalNamespace::PacketPool_1<__il::Gc<crate::GlobalNamespace::PingPacket>>>;
        }
    }
}
