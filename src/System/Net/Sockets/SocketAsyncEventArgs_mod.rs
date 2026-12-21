use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Sockets+SocketAsyncEventArgs")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "SocketAsyncEventArgs", feature = "System+Net+Sockets+SocketAsyncEventArgs")]
    class SocketAsyncEventArgs: crate::System::EventArgs {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub disposed: bool,
            pub in_progress: i32,
            pub remote_ep: __il::Gc<crate::System::Net::EndPoint>,
            pub current_socket: __il::Gc<crate::System::Net::Sockets::Socket>,
            pub socket_async_result: __il::Gc<crate::System::Net::Sockets::SocketAsyncResult>,
            pub _ConnectByNameError_k__BackingField: __il::Gc<crate::System::Exception>,
            pub _AcceptSocket_k__BackingField: __il::Gc<crate::System::Net::Sockets::Socket>,
            pub _BytesTransferred_k__BackingField: i32,
            pub _DisconnectReuseSocket_k__BackingField: bool,
            pub _LastOperation_k__BackingField: crate::System::Net::Sockets::SocketAsyncOperation,
            pub _ReceiveMessageFromPacketInfo_k__BackingField: crate::System::Net::Sockets::IPPacketInformation,
            pub _SendPacketsElements_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Net::Sockets::SendPacketsElement>>>,
            pub _SendPacketsFlags_k__BackingField: crate::System::Net::Sockets::TransmitFileOptions,
            pub _SendPacketsSendSize_k__BackingField: i32,
            pub _SocketError_k__BackingField: crate::System::Net::Sockets::SocketError,
            pub _SocketFlags_k__BackingField: crate::System::Net::Sockets::SocketFlags,
            pub _UserToken_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub Completed: __il::Gc<crate::System::EventHandler_1<__il::Gc<crate::System::Net::Sockets::SocketAsyncEventArgs>>>,
            pub _buffer: crate::System::Memory_1<u8>,
            pub _offset: i32,
            pub _count: i32,
            pub _bufferIsExplicitArray: bool,
            pub _bufferList: __il::Gc<crate::System::Collections::Generic::IList_1<crate::System::ArraySegment_1<u8>>>,
            pub _bufferListInternal: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ArraySegment_1<u8>>>,
        }
        methods {
            inst fn Complete_internal();
            inst fn Dispose_1() = "Dispose";
            inst fn Dispose__cordl_bool0(disposing: bool) = "Dispose";
            virtual(1) fn Finalize();
            ctor fn New_0();
            ctor fn New__cordl_bool1(flowExecutionContext: bool);
            virtual(5) fn OnCompleted(e: __il::Gc<crate::System::Net::Sockets::SocketAsyncEventArgs>);
            inst fn SetBuffer(buffer: crate::System::Memory_1<u8>);
            inst fn SetBytesTransferred(value: i32);
            inst fn SetCurrentSocket(socket: __il::Gc<crate::System::Net::Sockets::Socket>);
            inst fn SetLastOperation(op: crate::System::Net::Sockets::SocketAsyncOperation);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor__cordl_bool1(flowExecutionContext: bool) = ".ctor";
            inst fn add_Completed(value: __il::Gc<crate::System::EventHandler_1<__il::Gc<crate::System::Net::Sockets::SocketAsyncEventArgs>>>);
            inst fn get_AcceptSocket() -> __il::Gc<crate::System::Net::Sockets::Socket>;
            inst fn get_BufferList() -> __il::Gc<crate::System::Collections::Generic::IList_1<crate::System::ArraySegment_1<u8>>>;
            inst fn get_BytesTransferred() -> i32;
            inst fn get_Count() -> i32;
            inst fn get_CurrentSocket() -> __il::Gc<crate::System::Net::Sockets::Socket>;
            inst fn get_MemoryBuffer() -> crate::System::Memory_1<u8>;
            inst fn get_Offset() -> i32;
            inst fn get_SocketError() -> crate::System::Net::Sockets::SocketError;
            inst fn get_UserToken() -> __il::Gc<__il::Il2CppObject>;
            inst fn remove_Completed(value: __il::Gc<crate::System::EventHandler_1<__il::Gc<crate::System::Net::Sockets::SocketAsyncEventArgs>>>);
            inst fn set_AcceptSocket(value: __il::Gc<crate::System::Net::Sockets::Socket>);
            inst fn set_BytesTransferred(value: i32);
            inst fn set_LastOperation(value: crate::System::Net::Sockets::SocketAsyncOperation);
            inst fn set_RemoteEndPoint(value: __il::Gc<crate::System::Net::EndPoint>);
            inst fn set_SendPacketsSendSize(value: i32);
            inst fn set_SocketError(value: crate::System::Net::Sockets::SocketError);
            inst fn set_SocketFlags(value: crate::System::Net::Sockets::SocketFlags);
            inst fn set_UserToken(value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
