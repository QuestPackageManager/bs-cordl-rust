use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NetDataWriterExtensions")]
cordl_type! {
    #[il2cpp("", "NetDataWriterExtensions", feature = "NetDataWriterExtensions")]
    class NetDataWriterExtensions: __il::Il2CppObject {
        methods {
            static fn SetUpPacket_PacketOption0(netDataWriter: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, senderId: u8, receiverId: u8, packetOptions: crate::GlobalNamespace::PacketOption) = "SetUpPacket";
            static fn SetUpPacket_u8_1(netDataWriter: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, senderId: u8, receiverId: u8, packetOptions: u8) = "SetUpPacket";
        }
    }
}
