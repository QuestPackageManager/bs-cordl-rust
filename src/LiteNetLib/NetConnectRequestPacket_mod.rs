use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+NetConnectRequestPacket")]
cordl_type! {
    #[il2cpp("LiteNetLib", "NetConnectRequestPacket", feature = "LiteNetLib+NetConnectRequestPacket")]
    class NetConnectRequestPacket: __il::Il2CppObject {
        fields {
            pub ConnectionTime: i64,
            pub ConnectionNumber: u8,
            pub TargetAddress: __il::Gc<__il::Il2CppArray<u8>>,
            pub Data: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>,
        }
        consts {
            HeaderSize: i32 = 14i32;
        }
        methods {
            static fn FromData(packet: __il::Gc<crate::LiteNetLib::NetPacket>) -> __il::Gc<crate::LiteNetLib::NetConnectRequestPacket>;
            static fn GetProtocolId(packet: __il::Gc<crate::LiteNetLib::NetPacket>) -> i32;
            static fn Make(connectData: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>, addressBytes: __il::Gc<crate::System::Net::SocketAddress>, connectId: i64) -> __il::Gc<crate::LiteNetLib::NetPacket>;
            ctor fn New(connectionTime: i64, connectionNumber: u8, targetAddress: __il::Gc<__il::Il2CppArray<u8>>, data: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn _ctor(connectionTime: i64, connectionNumber: u8, targetAddress: __il::Gc<__il::Il2CppArray<u8>>, data: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) = ".ctor";
        }
    }
}
