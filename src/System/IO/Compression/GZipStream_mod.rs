use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+Compression+GZipStream")]
cordl_type! {
    #[il2cpp("System.IO.Compression", "GZipStream", feature = "System+IO+Compression+GZipStream")]
    class GZipStream: crate::System::IO::Stream {
        fields {
            pub _deflateStream: __il::Gc<crate::System::IO::Compression::DeflateStream>,
        }
        methods {
            virtual(25) fn BeginRead(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, asyncCallback: __il::Gc<crate::System::AsyncCallback>, asyncState: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(29) fn BeginWrite(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, asyncCallback: __il::Gc<crate::System::AsyncCallback>, asyncState: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            inst fn CheckDeflateStream();
            virtual(20) fn CopyTo(destination: __il::Gc<crate::System::IO::Stream>, bufferSize: i32);
            virtual(19) fn CopyToAsync(destination: __il::Gc<crate::System::IO::Stream>, bufferSize: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(22) fn Dispose(disposing: bool);
            virtual(26) fn EndRead(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(30) fn EndWrite(asyncResult: __il::Gc<crate::System::IAsyncResult>);
            virtual(23) fn Flush();
            virtual(24) fn FlushAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New_CompressionLevel2(stream: __il::Gc<crate::System::IO::Stream>, compressionLevel: crate::System::IO::Compression::CompressionLevel);
            ctor fn New_CompressionLevel__cordl_bool3(stream: __il::Gc<crate::System::IO::Stream>, compressionLevel: crate::System::IO::Compression::CompressionLevel, leaveOpen: bool);
            ctor fn New_CompressionMode0(stream: __il::Gc<crate::System::IO::Stream>, mode: crate::System::IO::Compression::CompressionMode);
            ctor fn New_CompressionMode__cordl_bool1(stream: __il::Gc<crate::System::IO::Stream>, mode: crate::System::IO::Compression::CompressionMode, leaveOpen: bool);
            virtual(27) fn ReadAsync_Il2CppArray_i32_i32_CancellationToken0(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>> = "ReadAsync";
            virtual(28) fn ReadAsync_Memory_1_CancellationToken1(buffer: crate::System::Memory_1<u8>, cancellationToken: crate::System::Threading::CancellationToken) -> crate::System::Threading::Tasks::ValueTask_1<i32> = "ReadAsync";
            virtual(37) fn ReadByte() -> i32;
            virtual(35) fn Read_Il2CppArray_i32_i32_0(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32 = "Read";
            virtual(36) fn Read_Span_1_1(buffer: crate::System::Span_1<u8>) -> i32 = "Read";
            virtual(33) fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            virtual(34) fn SetLength(value: i64);
            static fn ThrowStreamClosedException();
            virtual(31) fn WriteAsync_Il2CppArray_i32_i32_CancellationToken0(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteAsync";
            virtual(32) fn WriteAsync_ReadOnlyMemory_1_CancellationToken1(buffer: crate::System::ReadOnlyMemory_1<u8>, cancellationToken: crate::System::Threading::CancellationToken) -> crate::System::Threading::Tasks::ValueTask = "WriteAsync";
            virtual(38) fn Write_Il2CppArray_i32_i32_0(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) = "Write";
            virtual(39) fn Write_ReadOnlySpan_1_1(buffer: crate::System::ReadOnlySpan_1<u8>) = "Write";
            inst fn _ctor_CompressionLevel2(stream: __il::Gc<crate::System::IO::Stream>, compressionLevel: crate::System::IO::Compression::CompressionLevel) = ".ctor";
            inst fn _ctor_CompressionLevel__cordl_bool3(stream: __il::Gc<crate::System::IO::Stream>, compressionLevel: crate::System::IO::Compression::CompressionLevel, leaveOpen: bool) = ".ctor";
            inst fn _ctor_CompressionMode0(stream: __il::Gc<crate::System::IO::Stream>, mode: crate::System::IO::Compression::CompressionMode) = ".ctor";
            inst fn _ctor_CompressionMode__cordl_bool1(stream: __il::Gc<crate::System::IO::Stream>, mode: crate::System::IO::Compression::CompressionMode, leaveOpen: bool) = ".ctor";
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            virtual(12) fn get_Length() -> i64;
            virtual(13) fn get_Position() -> i64;
            virtual(14) fn set_Position(value: i64);
        }
    }
}
