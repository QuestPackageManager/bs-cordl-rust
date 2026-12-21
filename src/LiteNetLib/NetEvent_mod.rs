use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+NetEvent")]
cordl_type! {
    #[il2cpp("LiteNetLib", "NetEvent", feature = "LiteNetLib+NetEvent")]
    class NetEvent: __il::Il2CppObject {
        fields {
            pub Type: crate::LiteNetLib::NetEvent_EType,
            pub Peer: __il::Gc<crate::LiteNetLib::NetPeer>,
            pub RemoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>,
            pub UserData: __il::Gc<__il::Il2CppObject>,
            pub Latency: i32,
            pub ErrorCode: crate::System::Net::Sockets::SocketError,
            pub DisconnectReason: crate::LiteNetLib::DisconnectReason,
            pub ConnectionRequest: __il::Gc<crate::LiteNetLib::ConnectionRequest>,
            pub DeliveryMethod: crate::LiteNetLib::DeliveryMethod,
            pub DataReader: __il::Gc<crate::LiteNetLib::NetPacketReader>,
        }
        types {
            #[cfg(feature = "LiteNetLib+NetEvent+EType")]
            pub EType = crate::LiteNetLib::NetEvent_EType;
        }
        methods {
            ctor fn New(manager: __il::Gc<crate::LiteNetLib::NetManager>);
            inst fn _ctor(manager: __il::Gc<crate::LiteNetLib::NetManager>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+NetEvent+EType")]
cordl_type! {
    #[il2cpp("LiteNetLib", "NetEvent/EType")]
    enum NetEvent_EType: i32 {
        Broadcast = 6i32,
        Connect = 0i32,
        ConnectionLatencyUpdated = 5i32,
        ConnectionRequest = 7i32,
        Disconnect = 1i32,
        Error = 4i32,
        MessageDelivered = 8i32,
        Receive = 2i32,
        ReceiveUnconnected = 3i32,
    }
}
