use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Sockets+TcpListener")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "TcpListener", feature = "System+Net+Sockets+TcpListener")]
    class TcpListener: __il::Il2CppObject {
        fields {
            pub m_ServerSocketEP: __il::Gc<crate::System::Net::IPEndPoint>,
            pub m_ServerSocket: __il::Gc<crate::System::Net::Sockets::Socket>,
            pub m_Active: bool,
            pub m_ExclusiveAddressUse: bool,
        }
        methods {
            inst fn BeginAcceptTcpClient(callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            inst fn EndAcceptTcpClient(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<crate::System::Net::Sockets::TcpClient>;
            ctor fn New(localaddr: __il::Gc<crate::System::Net::IPAddress>, port: i32);
            inst fn Start_0() = "Start";
            inst fn Start_i32_1(backlog: i32) = "Start";
            inst fn Stop();
            inst fn _ctor(localaddr: __il::Gc<crate::System::Net::IPAddress>, port: i32) = ".ctor";
            inst fn get_LocalEndpoint() -> __il::Gc<crate::System::Net::EndPoint>;
        }
    }
}
