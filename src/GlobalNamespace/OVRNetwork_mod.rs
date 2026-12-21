use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRNetwork")]
cordl_type! {
    #[il2cpp("", "OVRNetwork", feature = "OVRNetwork")]
    class OVRNetwork: __il::Il2CppObject {
        consts {
            FrameHeaderMagicIdentifier: u32 = 1384359787u32;
            MaxBufferLength: i32 = 65536i32;
            MaxPayloadLength: i32 = 65524i32;
        }
        types {
            #[cfg(feature = "OVRNetwork+FrameHeader")]
            pub FrameHeader = crate::GlobalNamespace::OVRNetwork_FrameHeader;
            #[cfg(feature = "OVRNetwork+OVRNetworkTcpClient")]
            pub OVRNetworkTcpClient = crate::GlobalNamespace::OVRNetwork_OVRNetworkTcpClient;
            #[cfg(feature = "OVRNetwork+OVRNetworkTcpServer")]
            pub OVRNetworkTcpServer = crate::GlobalNamespace::OVRNetwork_OVRNetworkTcpServer;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRNetwork+FrameHeader")]
cordl_type! {
    #[il2cpp("", "OVRNetwork/FrameHeader", feature = "OVRNetwork+FrameHeader")]
    struct OVRNetwork_FrameHeader, packed = 1 {
        fields {
            pub protocolIdentifier: u32,
            pub payloadType: i32,
            pub payloadLength: i32,
        }
        consts {
            StructSize: i32 = 12i32;
        }
        methods {
            static fn FromBytes(arr: __il::Gc<__il::Il2CppArray<u8>>) -> crate::GlobalNamespace::OVRNetwork_FrameHeader;
            inst fn ToBytes() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
#[cfg(feature = "cordl_class_OVRNetwork+OVRNetworkTcpClient")]
cordl_type! {
    #[il2cpp("", "OVRNetwork/OVRNetworkTcpClient", feature = "OVRNetwork+OVRNetworkTcpClient")]
    class OVRNetwork_OVRNetworkTcpClient: __il::Il2CppObject {
        fields {
            pub connectionStateChangedCallback: __il::Gc<crate::System::Action>,
            pub payloadReceivedCallback: __il::Gc<crate::System::Action_4<i32, __il::Gc<__il::Il2CppArray<u8>>, i32, i32>>,
            pub tcpClient: __il::Gc<crate::System::Net::Sockets::TcpClient>,
            pub receivedBuffers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<u8>>>>,
            pub receivedBufferIndex: i32,
            pub receivedBufferDataSize: i32,
            pub readyReceiveDataEvent: __il::Gc<crate::System::Threading::ManualResetEvent>,
        }
        types {
            #[cfg(feature = "OVRNetwork+OVRNetworkTcpClient+ConnectionState")]
            pub ConnectionState = crate::GlobalNamespace::OVRNetwork_OVRNetworkTcpClient_ConnectionState;
        }
        methods {
            inst fn Connect(listeningPort: i32);
            inst fn ConnectCallback(ar: __il::Gc<crate::System::IAsyncResult>);
            inst fn Disconnect();
            ctor fn New();
            inst fn OnReadDataCallback(ar: __il::Gc<crate::System::IAsyncResult>);
            inst fn Tick();
            inst fn _ctor() = ".ctor";
            inst fn get_Connected() -> bool;
            inst fn get_connectionState() -> crate::GlobalNamespace::OVRNetwork_OVRNetworkTcpClient_ConnectionState;
        }
    }
}
#[cfg(feature = "cordl_class_OVRNetwork+OVRNetworkTcpClient+ConnectionState")]
cordl_type! {
    #[il2cpp("", "OVRNetwork/OVRNetworkTcpClient/ConnectionState")]
    enum OVRNetwork_OVRNetworkTcpClient_ConnectionState: i32 {
        Connected = 1i32,
        Connecting = 2i32,
        Disconnected = 0i32,
    }
}
#[cfg(feature = "cordl_class_OVRNetwork+OVRNetworkTcpServer")]
cordl_type! {
    #[il2cpp("", "OVRNetwork/OVRNetworkTcpServer", feature = "OVRNetwork+OVRNetworkTcpServer")]
    class OVRNetwork_OVRNetworkTcpServer: __il::Il2CppObject {
        fields {
            pub tcpListener: __il::Gc<crate::System::Net::Sockets::TcpListener>,
            pub clientsLock: __il::Gc<__il::Il2CppObject>,
            pub clients: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::Sockets::TcpClient>>>,
        }
        methods {
            inst fn Broadcast(payloadType: i32, payload: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn DoAcceptTcpClientCallback(ar: __il::Gc<crate::System::IAsyncResult>);
            inst fn DoWriteDataCallback(ar: __il::Gc<crate::System::IAsyncResult>);
            inst fn HasConnectedClient() -> bool;
            ctor fn New();
            inst fn StartListening(listeningPort: i32);
            inst fn StopListening();
            inst fn _ctor() = ".ctor";
        }
    }
}
