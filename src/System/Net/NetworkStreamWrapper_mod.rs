use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkStreamWrapper")]
cordl_type! {
    #[il2cpp("System.Net", "NetworkStreamWrapper", feature = "System+Net+NetworkStreamWrapper")]
    class NetworkStreamWrapper: crate::System::IO::Stream {
        fields {
            pub _client: __il::Gc<crate::System::Net::Sockets::TcpClient>,
            pub _networkStream: __il::Gc<crate::System::Net::Sockets::NetworkStream>,
        }
        methods {
            virtual(25) fn BeginRead(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(29) fn BeginWrite(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            inst fn Close(timeout: i32);
            inst fn CloseSocket();
            virtual(22) fn Dispose(disposing: bool);
            virtual(26) fn EndRead(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(30) fn EndWrite(asyncResult: __il::Gc<crate::System::IAsyncResult>);
            virtual(23) fn Flush();
            virtual(24) fn FlushAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New(client: __il::Gc<crate::System::Net::Sockets::TcpClient>);
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32) -> i32;
            virtual(27) fn ReadAsync(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            virtual(33) fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            virtual(34) fn SetLength(value: i64);
            inst fn SetSocketTimeoutOption(timeout: i32);
            virtual(38) fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32);
            virtual(31) fn WriteAsync(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _ctor(client: __il::Gc<crate::System::Net::Sockets::TcpClient>) = ".ctor";
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(10) fn get_CanTimeout() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            virtual(12) fn get_Length() -> i64;
            inst fn get_NetworkStream() -> __il::Gc<crate::System::Net::Sockets::NetworkStream>;
            virtual(13) fn get_Position() -> i64;
            virtual(15) fn get_ReadTimeout() -> i32;
            inst fn get_ServerAddress() -> __il::Gc<crate::System::Net::IPAddress>;
            inst fn get_Socket() -> __il::Gc<crate::System::Net::Sockets::Socket>;
            inst fn get_UsingSecureStream() -> bool;
            virtual(17) fn get_WriteTimeout() -> i32;
            inst fn set_NetworkStream(value: __il::Gc<crate::System::Net::Sockets::NetworkStream>);
            virtual(14) fn set_Position(value: i64);
            virtual(16) fn set_ReadTimeout(value: i32);
            virtual(18) fn set_WriteTimeout(value: i32);
        }
    }
}
