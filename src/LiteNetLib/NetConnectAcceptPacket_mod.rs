use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+NetConnectAcceptPacket")]
cordl_type! {
    #[il2cpp("LiteNetLib", "NetConnectAcceptPacket", feature = "LiteNetLib+NetConnectAcceptPacket")]
    class NetConnectAcceptPacket: __il::Il2CppObject {
        fields {
            pub ConnectionId: i64,
            pub ConnectionNumber: u8,
            pub IsReusedPeer: bool,
        }
        consts {
            Size: i32 = 11i32;
        }
        methods {
            static fn FromData(packet: __il::Gc<crate::LiteNetLib::NetPacket>) -> __il::Gc<crate::LiteNetLib::NetConnectAcceptPacket>;
            static fn Make(connectId: i64, connectNum: u8, reusedPeer: bool) -> __il::Gc<crate::LiteNetLib::NetPacket>;
            ctor fn New(connectionId: i64, connectionNumber: u8, isReusedPeer: bool);
            inst fn _ctor(connectionId: i64, connectionNumber: u8, isReusedPeer: bool) = ".ctor";
        }
    }
}
