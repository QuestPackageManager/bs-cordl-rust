use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+Compression+DeflateStream")]
cordl_type! {
    #[il2cpp("System.IO.Compression", "DeflateStream", feature = "System+IO+Compression+DeflateStream")]
    class DeflateStream: crate::System::IO::Stream {
        fields {
            pub base_stream: __il::Gc<crate::System::IO::Stream>,
            pub mode: crate::System::IO::Compression::CompressionMode,
            pub leaveOpen: bool,
            pub disposed: bool,
            pub native: __il::Gc<crate::System::IO::Compression::DeflateStreamNative>,
        }
        types {
            #[cfg(feature = "System+IO+Compression+DeflateStream+ReadMethod")]
            pub ReadMethod = crate::System::IO::Compression::DeflateStream_ReadMethod;
            #[cfg(feature = "System+IO+Compression+DeflateStream+WriteMethod")]
            pub WriteMethod = crate::System::IO::Compression::DeflateStream_WriteMethod;
        }
        methods {
            virtual(25) fn BeginRead(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, asyncCallback: __il::Gc<crate::System::AsyncCallback>, asyncState: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(29) fn BeginWrite(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, asyncCallback: __il::Gc<crate::System::AsyncCallback>, asyncState: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(22) fn Dispose(disposing: bool);
            virtual(26) fn EndRead(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(30) fn EndWrite(asyncResult: __il::Gc<crate::System::IAsyncResult>);
            virtual(1) fn Finalize();
            virtual(23) fn Flush();
            ctor fn New_CompressionLevel__cordl_bool__cordl_bool4(stream: __il::Gc<crate::System::IO::Stream>, compressionLevel: crate::System::IO::Compression::CompressionLevel, leaveOpen: bool, gzip: bool);
            ctor fn New_CompressionLevel__cordl_bool_i32_3(stream: __il::Gc<crate::System::IO::Stream>, compressionLevel: crate::System::IO::Compression::CompressionLevel, leaveOpen: bool, windowsBits: i32);
            ctor fn New_CompressionMode0(stream: __il::Gc<crate::System::IO::Stream>, mode: crate::System::IO::Compression::CompressionMode);
            ctor fn New_CompressionMode__cordl_bool__cordl_bool2(compressedStream: __il::Gc<crate::System::IO::Stream>, mode: crate::System::IO::Compression::CompressionMode, leaveOpen: bool, gzip: bool);
            ctor fn New_CompressionMode__cordl_bool_i32_1(stream: __il::Gc<crate::System::IO::Stream>, mode: crate::System::IO::Compression::CompressionMode, leaveOpen: bool, windowsBits: i32);
            virtual(35) fn Read(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            inst fn ReadAsyncMemory(destination: crate::System::Memory_1<u8>, cancellationToken: crate::System::Threading::CancellationToken) -> crate::System::Threading::Tasks::ValueTask_1<i32>;
            inst fn ReadCore(destination: crate::System::Span_1<u8>) -> i32;
            inst fn ReadInternal(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            virtual(33) fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            virtual(34) fn SetLength(value: i64);
            virtual(38) fn Write(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            inst fn WriteAsyncMemory(source: crate::System::ReadOnlyMemory_1<u8>, cancellationToken: crate::System::Threading::CancellationToken) -> crate::System::Threading::Tasks::ValueTask;
            inst fn WriteCore(source: crate::System::ReadOnlySpan_1<u8>);
            inst fn WriteInternal(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            inst fn _ctor_CompressionLevel__cordl_bool__cordl_bool4(stream: __il::Gc<crate::System::IO::Stream>, compressionLevel: crate::System::IO::Compression::CompressionLevel, leaveOpen: bool, gzip: bool) = ".ctor";
            inst fn _ctor_CompressionLevel__cordl_bool_i32_3(stream: __il::Gc<crate::System::IO::Stream>, compressionLevel: crate::System::IO::Compression::CompressionLevel, leaveOpen: bool, windowsBits: i32) = ".ctor";
            inst fn _ctor_CompressionMode0(stream: __il::Gc<crate::System::IO::Stream>, mode: crate::System::IO::Compression::CompressionMode) = ".ctor";
            inst fn _ctor_CompressionMode__cordl_bool__cordl_bool2(compressedStream: __il::Gc<crate::System::IO::Stream>, mode: crate::System::IO::Compression::CompressionMode, leaveOpen: bool, gzip: bool) = ".ctor";
            inst fn _ctor_CompressionMode__cordl_bool_i32_1(stream: __il::Gc<crate::System::IO::Stream>, mode: crate::System::IO::Compression::CompressionMode, leaveOpen: bool, windowsBits: i32) = ".ctor";
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            virtual(12) fn get_Length() -> i64;
            virtual(13) fn get_Position() -> i64;
            virtual(14) fn set_Position(value: i64);
        }
    }
}
#[cfg(feature = "cordl_class_System+IO+Compression+DeflateStream+ReadMethod")]
cordl_type! {
    #[il2cpp("System.IO.Compression", "DeflateStream/ReadMethod", feature = "System+IO+Compression+DeflateStream+ReadMethod")]
    class DeflateStream_ReadMethod: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(13) fn Invoke(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+IO+Compression+DeflateStream+WriteMethod")]
cordl_type! {
    #[il2cpp("System.IO.Compression", "DeflateStream/WriteMethod", feature = "System+IO+Compression+DeflateStream+WriteMethod")]
    class DeflateStream_WriteMethod: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(array: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
