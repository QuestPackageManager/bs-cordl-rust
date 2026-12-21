use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ENet+Peer")]
cordl_type! {
    #[il2cpp("ENet", "Peer", feature = "ENet+Peer")]
    struct Peer {
        fields {
            pub nativePeer: crate::System::IntPtr,
            pub nativeID: u32,
        }
        methods {
            inst fn ConfigureThrottle(interval: u32, acceleration: u32, deceleration: u32, threshold: u32);
            inst fn Disconnect(data: u32);
            inst fn DisconnectLater(data: u32);
            inst fn DisconnectNow(data: u32);
            inst fn Ping();
            inst fn PingInterval(interval: u32);
            inst fn Receive(channelID: __il::ByRefMut<u8>, packet: __il::ByRefMut<crate::ENet::Packet>) -> bool;
            inst fn Reset();
            inst fn Send(channelID: u8, packet: __il::ByRefMut<crate::ENet::Packet>) -> i32;
            inst fn ThrowIfNotCreated();
            inst fn Timeout(timeoutLimit: u32, timeoutMinimum: u32, timeoutMaximum: u32);
            inst fn _ctor(peer: crate::System::IntPtr) = ".ctor";
            inst fn get_BytesReceived() -> u64;
            inst fn get_BytesSent() -> u64;
            inst fn get_Data() -> crate::System::IntPtr;
            inst fn get_ID() -> u32;
            inst fn get_IP() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IsSet() -> bool;
            inst fn get_LastReceiveTime() -> u32;
            inst fn get_LastRoundTripTime() -> u32;
            inst fn get_LastSendTime() -> u32;
            inst fn get_MTU() -> u32;
            inst fn get_NativeData() -> crate::System::IntPtr;
            inst fn get_PacketsLost() -> u64;
            inst fn get_PacketsSent() -> u64;
            inst fn get_PacketsThrottle() -> f32;
            inst fn get_Port() -> u16;
            inst fn get_RoundTripTime() -> u32;
            inst fn get_State() -> crate::ENet::PeerState;
            inst fn set_Data(value: crate::System::IntPtr);
            inst fn set_NativeData(value: crate::System::IntPtr);
        }
    }
}
