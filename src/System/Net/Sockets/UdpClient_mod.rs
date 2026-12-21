use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Sockets+UdpClient")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "UdpClient", feature = "System+Net+Sockets+UdpClient")]
    class UdpClient: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_ClientSocket: __il::Gc<crate::System::Net::Sockets::Socket>,
            pub m_Active: bool,
            pub m_Buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub m_Family: crate::System::Net::Sockets::AddressFamily,
            pub m_CleanedUp: bool,
            pub m_IsBroadcast: bool,
        }
        methods {
            inst fn BeginReceive(requestCallback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            inst fn BeginSend(datagram: __il::Gc<__il::Il2CppArray<u8>>, bytes: i32, endPoint: __il::Gc<crate::System::Net::IPEndPoint>, requestCallback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            inst fn CheckForBroadcast(ipAddress: __il::Gc<crate::System::Net::IPAddress>);
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn EndReceive(asyncResult: __il::Gc<crate::System::IAsyncResult>, remoteEP: __il::ByRefMut<__il::Gc<crate::System::Net::IPEndPoint>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn EndSend(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> i32;
            inst fn FreeResources();
            static fn IsBroadcast(address: __il::Gc<crate::System::Net::IPAddress>) -> bool;
            ctor fn New(family: crate::System::Net::Sockets::AddressFamily);
            inst fn ReceiveAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::Net::Sockets::UdpReceiveResult>>;
            inst fn SendAsync(datagram: __il::Gc<__il::Il2CppArray<u8>>, bytes: i32, endPoint: __il::Gc<crate::System::Net::IPEndPoint>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            inst fn _ReceiveAsync_b__65_0(callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult> = "<ReceiveAsync>b__65_0";
            inst fn _ReceiveAsync_b__65_1(ar: __il::Gc<crate::System::IAsyncResult>) -> crate::System::Net::Sockets::UdpReceiveResult = "<ReceiveAsync>b__65_1";
            inst fn _ctor(family: crate::System::Net::Sockets::AddressFamily) = ".ctor";
            inst fn createClientSocket();
            inst fn get_Client() -> __il::Gc<crate::System::Net::Sockets::Socket>;
            inst fn set_Client(value: __il::Gc<crate::System::Net::Sockets::Socket>);
        }
    }
}
