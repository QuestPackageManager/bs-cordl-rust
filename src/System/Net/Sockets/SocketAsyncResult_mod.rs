use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Sockets+SocketAsyncResult")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "SocketAsyncResult", feature = "System+Net+Sockets+SocketAsyncResult")]
    class SocketAsyncResult: crate::System::IOAsyncResult {
        fields {
            pub socket: __il::Gc<crate::System::Net::Sockets::Socket>,
            pub operation: crate::System::Net::Sockets::SocketOperation,
            pub DelayedException: __il::Gc<crate::System::Exception>,
            pub EndPoint: __il::Gc<crate::System::Net::EndPoint>,
            pub Buffer: crate::System::Memory_1<u8>,
            pub Offset: i32,
            pub Size: i32,
            pub SockFlags: crate::System::Net::Sockets::SocketFlags,
            pub AcceptSocket: __il::Gc<crate::System::Net::Sockets::Socket>,
            pub Addresses: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Net::IPAddress>>>,
            pub Port: i32,
            pub Buffers: __il::Gc<crate::System::Collections::Generic::IList_1<crate::System::ArraySegment_1<u8>>>,
            pub ReuseSocket: bool,
            pub CurrentAddress: i32,
            pub AcceptedSocket: __il::Gc<crate::System::Net::Sockets::Socket>,
            pub Total: i32,
            pub error: i32,
            pub EndCalled: i32,
        }
        methods {
            inst fn CheckIfThrowDelayedException();
            virtual(8) fn CompleteDisposed();
            inst fn Complete_0() = "Complete";
            inst fn Complete_Exception4(e: __il::Gc<crate::System::Exception>) = "Complete";
            inst fn Complete_Exception__cordl_bool3(e: __il::Gc<crate::System::Exception>, synch: bool) = "Complete";
            inst fn Complete_Socket5(s: __il::Gc<crate::System::Net::Sockets::Socket>) = "Complete";
            inst fn Complete_Socket_i32_6(s: __il::Gc<crate::System::Net::Sockets::Socket>, total: i32) = "Complete";
            inst fn Complete__cordl_bool1(synch: bool) = "Complete";
            inst fn Complete_i32_2(total: i32) = "Complete";
            inst fn Init(socket: __il::Gc<crate::System::Net::Sockets::Socket>, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>, operation: crate::System::Net::Sockets::SocketOperation);
            ctor fn New_0();
            ctor fn New_Socket_AsyncCallback_Il2CppObject_SocketOperation1(socket: __il::Gc<crate::System::Net::Sockets::Socket>, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>, operation: crate::System::Net::Sockets::SocketOperation);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Socket_AsyncCallback_Il2CppObject_SocketOperation1(socket: __il::Gc<crate::System::Net::Sockets::Socket>, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>, operation: crate::System::Net::Sockets::SocketOperation) = ".ctor";
            inst fn get_ErrorCode() -> crate::System::Net::Sockets::SocketError;
            inst fn get_Handle() -> crate::System::IntPtr;
        }
    }
}
