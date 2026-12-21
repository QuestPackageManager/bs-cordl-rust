use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_KickPlayerPacket")]
cordl_type! {
    #[il2cpp("", "KickPlayerPacket", feature = "KickPlayerPacket")]
    class KickPlayerPacket: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IPoolablePacket,
            crate::LiteNetLib::Utils::INetSerializable,
        }
        fields {
            pub disconnectedReason: crate::GlobalNamespace::DisconnectedReason,
        }
        methods {
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn Init(disconnectedReason: crate::GlobalNamespace::DisconnectedReason) -> __il::Gc<crate::GlobalNamespace::KickPlayerPacket>;
            ctor fn New();
            inst fn Release();
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor() = ".ctor";
            static fn get_pool() -> __il::Gc<crate::GlobalNamespace::PacketPool_1<__il::Gc<crate::GlobalNamespace::KickPlayerPacket>>>;
        }
    }
}
