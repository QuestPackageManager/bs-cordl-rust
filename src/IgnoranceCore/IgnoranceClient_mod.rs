use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IgnoranceCore+IgnoranceClient")]
cordl_type! {
    #[il2cpp("IgnoranceCore", "IgnoranceClient", feature = "IgnoranceCore+IgnoranceClient")]
    class IgnoranceClient: __il::Il2CppObject {
        fields {
            pub ConnectAddress: __il::Gc<__il::Il2CppString>,
            pub ConnectPort: i32,
            pub ExpectedChannels: i32,
            pub PollTime: i32,
            pub MaximumPacketSize: i32,
            pub Verbosity: i32,
            pub IncomingOutgoingBufferSize: i32,
            pub ConnectionEventBufferSize: i32,
            pub UseSsl: bool,
            pub ValidateCertificate: bool,
            pub RootCertificatePath: __il::Gc<__il::Il2CppString>,
            pub RootCertificate: __il::Gc<__il::Il2CppString>,
            pub Incoming: __il::Gc<crate::IgnoranceThirdparty::RingBuffer_1<crate::IgnoranceCore::IgnoranceIncomingPacket>>,
            pub Outgoing: __il::Gc<crate::IgnoranceThirdparty::RingBuffer_1<crate::IgnoranceCore::IgnoranceOutgoingPacket>>,
            pub Commands: __il::Gc<crate::IgnoranceThirdparty::RingBuffer_1<crate::IgnoranceCore::IgnoranceCommandPacket>>,
            pub ConnectionEvents: __il::Gc<crate::IgnoranceThirdparty::RingBuffer_1<crate::IgnoranceCore::IgnoranceConnectionEvent>>,
            pub DisconnectionEvents: __il::Gc<crate::IgnoranceThirdparty::RingBuffer_1<crate::IgnoranceCore::IgnoranceConnectionEvent>>,
            pub StatusUpdates: __il::Gc<crate::IgnoranceThirdparty::RingBuffer_1<crate::IgnoranceCore::IgnoranceClientStats>>,
            pub CeaseOperation: bool,
            pub WorkerThread: __il::Gc<crate::System::Threading::Thread>,
        }
        types {
            #[cfg(feature = "IgnoranceCore+IgnoranceClient+ThreadParamInfo")]
            pub ThreadParamInfo = crate::IgnoranceCore::IgnoranceClient_ThreadParamInfo;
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
#[cfg(feature = "cordl_class_IgnoranceCore+IgnoranceClient+ThreadParamInfo")]
cordl_type! {
    #[il2cpp("IgnoranceCore", "IgnoranceClient/ThreadParamInfo", feature = "IgnoranceCore+IgnoranceClient+ThreadParamInfo")]
    struct IgnoranceClient_ThreadParamInfo {
        fields {
            pub Channels: i32,
            pub PollTime: i32,
            pub Port: i32,
            pub PacketSizeLimit: i32,
            pub Verbosity: i32,
            pub Address: __il::Gc<__il::Il2CppString>,
            pub UseSsl: bool,
            pub ValidateCertificate: bool,
            pub RootCertificatePath: __il::Gc<__il::Il2CppString>,
            pub RootCertificate: __il::Gc<__il::Il2CppString>,
        }
    }
}
