use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SyncTimePacket")]
cordl_type! {
    #[il2cpp("", "SyncTimePacket", feature = "SyncTimePacket")]
    class SyncTimePacket: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IPoolablePacket,
            crate::LiteNetLib::Utils::INetSerializable,
        }
        fields {
            pub syncTime: i64,
        }
        methods {
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Init(syncTime: i64) -> __il::Gc<crate::GlobalNamespace::SyncTimePacket>;
            ctor fn New();
            inst fn Release();
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
            static fn get_pool() -> __il::Gc<crate::GlobalNamespace::PacketPool_1<__il::Gc<crate::GlobalNamespace::SyncTimePacket>>>;
        }
    }
}
