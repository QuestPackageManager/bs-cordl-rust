use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Sockets+TcpClient")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "TcpClient", feature = "System+Net+Sockets+TcpClient")]
    class TcpClient: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_ClientSocket: __il::Gc<crate::System::Net::Sockets::Socket>,
            pub m_Active: bool,
            pub m_DataStream: __il::Gc<crate::System::Net::Sockets::NetworkStream>,
            pub m_Family: crate::System::Net::Sockets::AddressFamily,
            pub m_CleanedUp: bool,
        }
        methods {
            inst fn BeginConnect(host: __il::Gc<__il::Il2CppString>, port: i32, requestCallback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            inst fn Close();
            inst fn ConnectAsync(host: __il::Gc<__il::Il2CppString>, port: i32) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn Connect_IPEndPoint1(remoteEP: __il::Gc<crate::System::Net::IPEndPoint>) = "Connect";
            inst fn Connect_Il2CppString_i32_0(hostname: __il::Gc<__il::Il2CppString>, port: i32) = "Connect";
            inst fn Dispose_1() = "Dispose";
            virtual(5) fn Dispose__cordl_bool0(disposing: bool) = "Dispose";
            inst fn EndConnect(asyncResult: __il::Gc<crate::System::IAsyncResult>);
            virtual(1) fn Finalize();
            inst fn GetStream() -> __il::Gc<crate::System::Net::Sockets::NetworkStream>;
            ctor fn New_0();
            ctor fn New_AddressFamily1(family: crate::System::Net::Sockets::AddressFamily);
            ctor fn New_Socket2(acceptedSocket: __il::Gc<crate::System::Net::Sockets::Socket>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_AddressFamily1(family: crate::System::Net::Sockets::AddressFamily) = ".ctor";
            inst fn _ctor_Socket2(acceptedSocket: __il::Gc<crate::System::Net::Sockets::Socket>) = ".ctor";
            inst fn get_Client() -> __il::Gc<crate::System::Net::Sockets::Socket>;
            inst fn get_Connected() -> bool;
            inst fn initialize();
            inst fn set_Client(value: __il::Gc<crate::System::Net::Sockets::Socket>);
        }
    }
}
