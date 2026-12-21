use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+Utils+NtpRequest")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "NtpRequest", feature = "LiteNetLib+Utils+NtpRequest")]
    class NtpRequest: __il::Il2CppObject {
        implements {
            crate::LiteNetLib::INetSocketListener,
        }
        fields {
            pub _socket: __il::Gc<crate::LiteNetLib::NetSocket>,
            pub _onRequestComplete: __il::Gc<crate::System::Action_1<__il::Gc<crate::LiteNetLib::Utils::NtpPacket>>>,
            pub _ntpEndPoint: __il::Gc<crate::System::Net::IPEndPoint>,
        }
        consts {
            DefaultPort: i32 = 123i32;
        }
        methods {
            inst fn Close();
            static fn Create_IPAddress_Action_1_1(ipAddress: __il::Gc<crate::System::Net::IPAddress>, onRequestComplete: __il::Gc<crate::System::Action_1<__il::Gc<crate::LiteNetLib::Utils::NtpPacket>>>) -> __il::Gc<crate::LiteNetLib::Utils::NtpRequest> = "Create";
            static fn Create_IPEndPoint_Action_1_0(endPoint: __il::Gc<crate::System::Net::IPEndPoint>, onRequestComplete: __il::Gc<crate::System::Action_1<__il::Gc<crate::LiteNetLib::Utils::NtpPacket>>>) -> __il::Gc<crate::LiteNetLib::Utils::NtpRequest> = "Create";
            static fn Create_Il2CppString_Action_1_3(ntpServerAddress: __il::Gc<__il::Il2CppString>, onRequestComplete: __il::Gc<crate::System::Action_1<__il::Gc<crate::LiteNetLib::Utils::NtpPacket>>>) -> __il::Gc<crate::LiteNetLib::Utils::NtpRequest> = "Create";
            static fn Create_Il2CppString_i32_Action_1_2(ntpServerAddress: __il::Gc<__il::Il2CppString>, port: i32, onRequestComplete: __il::Gc<crate::System::Action_1<__il::Gc<crate::LiteNetLib::Utils::NtpPacket>>>) -> __il::Gc<crate::LiteNetLib::Utils::NtpRequest> = "Create";
            inst fn LiteNetLib_INetSocketListener_OnMessageReceived(data: __il::Gc<__il::Il2CppArray<u8>>, length: i32, errorCode: crate::System::Net::Sockets::SocketError, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>) = "LiteNetLib.INetSocketListener.OnMessageReceived";
            ctor fn New(endPoint: __il::Gc<crate::System::Net::IPEndPoint>, onRequestComplete: __il::Gc<crate::System::Action_1<__il::Gc<crate::LiteNetLib::Utils::NtpPacket>>>);
            inst fn Send();
            inst fn _ctor(endPoint: __il::Gc<crate::System::Net::IPEndPoint>, onRequestComplete: __il::Gc<crate::System::Action_1<__il::Gc<crate::LiteNetLib::Utils::NtpPacket>>>) = ".ctor";
        }
    }
}
