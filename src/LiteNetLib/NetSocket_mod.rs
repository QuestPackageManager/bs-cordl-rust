use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+NetSocket")]
cordl_type! {
    #[il2cpp("LiteNetLib", "NetSocket", feature = "LiteNetLib+NetSocket")]
    class NetSocket: __il::Il2CppObject {
        fields {
            pub _udpSocketv4: __il::Gc<crate::System::Net::Sockets::Socket>,
            pub _udpSocketv6: __il::Gc<crate::System::Net::Sockets::Socket>,
            pub _threadv4: __il::Gc<crate::System::Threading::Thread>,
            pub _threadv6: __il::Gc<crate::System::Threading::Thread>,
            pub _listener: __il::Gc<crate::LiteNetLib::INetSocketListener>,
            pub _LocalPort_k__BackingField: i32,
            pub IsRunning: bool,
        }
        consts {
            ReceivePollingTime: i32 = 500000i32;
            SioUdpConnreset: i32 = -1744830452i32;
        }
        methods {
            inst fn Bind(addressIPv4: __il::Gc<crate::System::Net::IPAddress>, addressIPv6: __il::Gc<crate::System::Net::IPAddress>, port: i32, reuseAddress: bool, ipv6: bool, priority: crate::System::Threading::ThreadPriority) -> bool;
            inst fn BindSocket(socket: __il::Gc<crate::System::Net::Sockets::Socket>, ep: __il::Gc<crate::System::Net::IPEndPoint>, reuseAddress: bool) -> bool;
            inst fn Close(suspend: bool);
            inst fn IsActive() -> bool;
            ctor fn New(listener: __il::Gc<crate::LiteNetLib::INetSocketListener>);
            inst fn ReceiveLogic(state: __il::Gc<__il::Il2CppObject>);
            inst fn SendBroadcast(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, port: i32) -> bool;
            inst fn SendTo(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, errorCode: __il::ByRefMut<crate::System::Net::Sockets::SocketError>) -> i32;
            inst fn _ctor(listener: __il::Gc<crate::LiteNetLib::INetSocketListener>) = ".ctor";
            inst fn get_LocalPort() -> i32;
            inst fn get_Ttl() -> i16;
            inst fn set_LocalPort(value: i32);
            inst fn set_Ttl(value: i16);
        }
    }
}
