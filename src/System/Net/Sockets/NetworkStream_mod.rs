use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Sockets+NetworkStream")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "NetworkStream", feature = "System+Net+Sockets+NetworkStream")]
    class NetworkStream: crate::System::IO::Stream {
        fields {
            pub _streamSocket: __il::Gc<crate::System::Net::Sockets::Socket>,
            pub _ownsSocket: bool,
            pub _readable: bool,
            pub _writeable: bool,
            pub _closeTimeout: i32,
            pub _cleanedUp: bool,
            pub _currentReadTimeout: i32,
            pub _currentWriteTimeout: i32,
        }
        methods {
            virtual(25) fn BeginRead(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(29) fn BeginWrite(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            inst fn Close(timeout: i32);
            virtual(22) fn Dispose(disposing: bool);
            virtual(26) fn EndRead(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(30) fn EndWrite(asyncResult: __il::Gc<crate::System::IAsyncResult>);
            virtual(1) fn Finalize();
            virtual(23) fn Flush();
            virtual(24) fn FlushAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New_FileAccess__cordl_bool2(socket: __il::Gc<crate::System::Net::Sockets::Socket>, access: crate::System::IO::FileAccess, ownsSocket: bool);
            ctor fn New_Socket0(socket: __il::Gc<crate::System::Net::Sockets::Socket>);
            ctor fn New__cordl_bool1(socket: __il::Gc<crate::System::Net::Sockets::Socket>, ownsSocket: bool);
            virtual(27) fn ReadAsync_Il2CppArray_i32_i32_CancellationToken0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>> = "ReadAsync";
            virtual(28) fn ReadAsync_Memory_1_CancellationToken1(buffer: crate::System::Memory_1<u8>, cancellationToken: crate::System::Threading::CancellationToken) -> crate::System::Threading::Tasks::ValueTask_1<i32> = "ReadAsync";
            virtual(37) fn ReadByte() -> i32;
            virtual(35) fn Read_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32) -> i32 = "Read";
            virtual(36) fn Read_Span_1_1(destination: crate::System::Span_1<u8>) -> i32 = "Read";
            virtual(33) fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            virtual(34) fn SetLength(value: i64);
            inst fn SetSocketTimeoutOption(mode: crate::System::Net::Sockets::SocketShutdown, timeout: i32, silent: bool);
            virtual(31) fn WriteAsync_Il2CppArray_i32_i32_CancellationToken0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteAsync";
            virtual(32) fn WriteAsync_ReadOnlyMemory_1_CancellationToken1(buffer: crate::System::ReadOnlyMemory_1<u8>, cancellationToken: crate::System::Threading::CancellationToken) -> crate::System::Threading::Tasks::ValueTask = "WriteAsync";
            virtual(40) fn WriteByte(value: u8);
            virtual(38) fn Write_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32) = "Write";
            virtual(39) fn Write_ReadOnlySpan_1_1(source: crate::System::ReadOnlySpan_1<u8>) = "Write";
            inst fn _ctor_FileAccess__cordl_bool2(socket: __il::Gc<crate::System::Net::Sockets::Socket>, access: crate::System::IO::FileAccess, ownsSocket: bool) = ".ctor";
            inst fn _ctor_Socket0(socket: __il::Gc<crate::System::Net::Sockets::Socket>) = ".ctor";
            inst fn _ctor__cordl_bool1(socket: __il::Gc<crate::System::Net::Sockets::Socket>, ownsSocket: bool) = ".ctor";
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(10) fn get_CanTimeout() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            virtual(42) fn get_DataAvailable() -> bool;
            inst fn get_InternalSocket() -> __il::Gc<crate::System::Net::Sockets::Socket>;
            virtual(12) fn get_Length() -> i64;
            virtual(13) fn get_Position() -> i64;
            virtual(15) fn get_ReadTimeout() -> i32;
            virtual(17) fn get_WriteTimeout() -> i32;
            virtual(14) fn set_Position(value: i64);
            virtual(16) fn set_ReadTimeout(value: i32);
            virtual(18) fn set_WriteTimeout(value: i32);
        }
    }
}
