use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ENet+Host")]
cordl_type! {
    #[il2cpp("ENet", "Host", feature = "ENet+Host")]
    class Host: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub nativeHost: crate::System::IntPtr,
        }
        methods {
            inst fn Broadcast_Il2CppArray2(channelID: u8, packet: __il::ByRefMut<crate::ENet::Packet>, peers: __il::Gc<__il::Il2CppArray<crate::ENet::Peer>>) = "Broadcast";
            inst fn Broadcast_Peer1(channelID: u8, packet: __il::ByRefMut<crate::ENet::Packet>, excludedPeer: crate::ENet::Peer) = "Broadcast";
            inst fn Broadcast_u8_ByRefMut0(channelID: u8, packet: __il::ByRefMut<crate::ENet::Packet>) = "Broadcast";
            inst fn CheckEvents(event: __il::ByRefMut<crate::ENet::Event>) -> i32;
            inst fn Connect_Address0(address: crate::ENet::Address) -> crate::ENet::Peer = "Connect";
            inst fn Connect_i32_1(address: crate::ENet::Address, channelLimit: i32) -> crate::ENet::Peer = "Connect";
            inst fn Connect_i32_u32_2(address: crate::ENet::Address, channelLimit: i32, data: u32) -> crate::ENet::Peer = "Connect";
            inst fn Create(address: crate::System::Nullable_1<crate::ENet::Address>, peerLimit: i32, channelLimit: i32, incomingBandwidth: u32, outgoingBandwidth: u32, bufferSize: i32, sslConfiguration: crate::ENet::SslConfiguration);
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            virtual(1) fn Finalize();
            inst fn Flush();
            ctor fn New();
            inst fn PreventConnections(state: bool);
            inst fn Service(timeout: i32, event: __il::ByRefMut<crate::ENet::Event>) -> i32;
            inst fn SetBandwidthLimit(incomingBandwidth: u32, outgoingBandwidth: u32);
            inst fn SetChannelLimit(channelLimit: i32);
            inst fn SetChecksumCallback_ChecksumCallback1(callback: __il::Gc<crate::ENet::ChecksumCallback>) = "SetChecksumCallback";
            inst fn SetChecksumCallback_IntPtr0(callback: crate::System::IntPtr) = "SetChecksumCallback";
            inst fn SetInterceptCallback_IntPtr0(callback: crate::System::IntPtr) = "SetInterceptCallback";
            inst fn SetInterceptCallback_InterceptCallback1(callback: __il::Gc<crate::ENet::InterceptCallback>) = "SetInterceptCallback";
            inst fn SetMaxDuplicatePeers(number: u16);
            static fn ThrowIfChannelsExceeded(channelLimit: i32);
            inst fn ThrowIfNotCreated();
            inst fn _ctor() = ".ctor";
            inst fn get_BytesReceived() -> u32;
            inst fn get_BytesSent() -> u32;
            inst fn get_IsSet() -> bool;
            inst fn get_NativeData() -> crate::System::IntPtr;
            inst fn get_PacketsReceived() -> u32;
            inst fn get_PacketsSent() -> u32;
            inst fn get_PeersCount() -> u32;
            inst fn set_NativeData(value: crate::System::IntPtr);
        }
    }
}
