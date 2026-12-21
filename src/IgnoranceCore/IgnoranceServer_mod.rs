use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IgnoranceCore+IgnoranceServer")]
cordl_type! {
    #[il2cpp("IgnoranceCore", "IgnoranceServer", feature = "IgnoranceCore+IgnoranceServer")]
    class IgnoranceServer: __il::Il2CppObject {
        fields {
            pub BindAddress: __il::Gc<__il::Il2CppString>,
            pub BindPort: i32,
            pub MaximumChannels: i32,
            pub MaximumPeers: i32,
            pub MaximumPacketSize: i32,
            pub PollTime: i32,
            pub Verbosity: i32,
            pub IncomingOutgoingBufferSize: i32,
            pub ConnectionEventBufferSize: i32,
            pub IsFruityDevice: bool,
            pub BindAllInterfaces: bool,
            pub UseSsl: bool,
            pub CertificatePath: __il::Gc<__il::Il2CppString>,
            pub Certificate: __il::Gc<__il::Il2CppString>,
            pub PrivateKeyPath: __il::Gc<__il::Il2CppString>,
            pub PrivateKey: __il::Gc<__il::Il2CppString>,
            pub CeaseOperation: bool,
            pub Incoming: __il::Gc<crate::IgnoranceThirdparty::RingBuffer_1<crate::IgnoranceCore::IgnoranceIncomingPacket>>,
            pub Outgoing: __il::Gc<crate::IgnoranceThirdparty::RingBuffer_1<crate::IgnoranceCore::IgnoranceOutgoingPacket>>,
            pub Commands: __il::Gc<crate::IgnoranceThirdparty::RingBuffer_1<crate::IgnoranceCore::IgnoranceCommandPacket>>,
            pub ConnectionEvents: __il::Gc<crate::IgnoranceThirdparty::RingBuffer_1<crate::IgnoranceCore::IgnoranceConnectionEvent>>,
            pub DisconnectionEvents: __il::Gc<crate::IgnoranceThirdparty::RingBuffer_1<crate::IgnoranceCore::IgnoranceConnectionEvent>>,
            pub StatusUpdates: __il::Gc<crate::IgnoranceThirdparty::RingBuffer_1<crate::IgnoranceCore::IgnoranceServerStats>>,
            pub RecycledServerStatBlocks: __il::Gc<crate::IgnoranceThirdparty::RingBuffer_1<crate::IgnoranceCore::IgnoranceServerStats>>,
            pub WorkerThread: __il::Gc<crate::System::Threading::Thread>,
        }
        types {
            #[cfg(feature = "IgnoranceCore+IgnoranceServer+ThreadParamInfo")]
            pub ThreadParamInfo = crate::IgnoranceCore::IgnoranceServer_ThreadParamInfo;
        }
        methods {
            ctor fn New();
            inst fn SetupRingBuffersIfNull();
            inst fn Start();
            inst fn Stop();
            inst fn ThreadWorker(parameters: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_IsAlive() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_IgnoranceCore+IgnoranceServer+ThreadParamInfo")]
cordl_type! {
    #[il2cpp("IgnoranceCore", "IgnoranceServer/ThreadParamInfo", feature = "IgnoranceCore+IgnoranceServer+ThreadParamInfo")]
    struct IgnoranceServer_ThreadParamInfo {
        fields {
            pub IsFruityDevice: bool,
            pub BindAllInterfaces: bool,
            pub Channels: i32,
            pub Peers: i32,
            pub PollTime: i32,
            pub Port: i32,
            pub PacketSizeLimit: i32,
            pub Verbosity: i32,
            pub Address: __il::Gc<__il::Il2CppString>,
            pub UseSsl: bool,
            pub CertificatePath: __il::Gc<__il::Il2CppString>,
            pub Certificate: __il::Gc<__il::Il2CppString>,
            pub PrivateKeyPath: __il::Gc<__il::Il2CppString>,
            pub PrivateKey: __il::Gc<__il::Il2CppString>,
        }
    }
}
