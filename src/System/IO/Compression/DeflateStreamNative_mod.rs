use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+Compression+DeflateStreamNative")]
cordl_type! {
    #[il2cpp("System.IO.Compression", "DeflateStreamNative", feature = "System+IO+Compression+DeflateStreamNative")]
    class DeflateStreamNative: __il::Il2CppObject {
        fields {
            pub feeder: __il::Gc<crate::System::IO::Compression::DeflateStreamNative_UnmanagedReadOrWrite>,
            pub base_stream: __il::Gc<crate::System::IO::Stream>,
            pub z_stream: __il::Gc<crate::System::IO::Compression::DeflateStreamNative_SafeDeflateStreamHandle>,
            pub data: crate::System::Runtime::InteropServices::GCHandle,
            pub disposed: bool,
            pub io_buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub last_error: __il::Gc<crate::System::Exception>,
        }
        types {
            #[cfg(feature = "System+IO+Compression+DeflateStreamNative+SafeDeflateStreamHandle")]
            pub SafeDeflateStreamHandle = crate::System::IO::Compression::DeflateStreamNative_SafeDeflateStreamHandle;
            #[cfg(feature = "System+IO+Compression+DeflateStreamNative+UnmanagedReadOrWrite")]
            pub UnmanagedReadOrWrite = crate::System::IO::Compression::DeflateStreamNative_UnmanagedReadOrWrite;
        }
        methods {
            inst fn CheckResult(result: i32, _cordl_where: __il::Gc<__il::Il2CppString>);
            static fn CloseZStream(stream: crate::System::IntPtr) -> i32;
            static fn Create(compressedStream: __il::Gc<crate::System::IO::Stream>, mode: crate::System::IO::Compression::CompressionMode, gzip: bool) -> __il::Gc<crate::System::IO::Compression::DeflateStreamNative>;
            static fn CreateZStream(compress: crate::System::IO::Compression::CompressionMode, gzip: bool, feeder: __il::Gc<crate::System::IO::Compression::DeflateStreamNative_UnmanagedReadOrWrite>, data: crate::System::IntPtr) -> __il::Gc<crate::System::IO::Compression::DeflateStreamNative_SafeDeflateStreamHandle>;
            inst fn Dispose(disposing: bool);
            virtual(1) fn Finalize();
            inst fn Flush_0() = "Flush";
            static fn Flush_DeflateStreamNative_SafeDeflateStreamHandle1(stream: __il::Gc<crate::System::IO::Compression::DeflateStreamNative_SafeDeflateStreamHandle>) -> i32 = "Flush";
            ctor fn New();
            static fn ReadZStream_DeflateStreamNative_SafeDeflateStreamHandle_IntPtr_i32_1(stream: __il::Gc<crate::System::IO::Compression::DeflateStreamNative_SafeDeflateStreamHandle>, buffer: crate::System::IntPtr, length: i32) -> i32 = "ReadZStream";
            inst fn ReadZStream_IntPtr_i32_0(buffer: crate::System::IntPtr, length: i32) -> i32 = "ReadZStream";
            static fn UnmanagedRead_IntPtr0(buffer: crate::System::IntPtr, length: i32, data: crate::System::IntPtr) -> i32 = "UnmanagedRead";
            inst fn UnmanagedRead_IntPtr_i32_1(buffer: crate::System::IntPtr, length: i32) -> i32 = "UnmanagedRead";
            static fn UnmanagedWrite_IntPtr0(buffer: crate::System::IntPtr, length: i32, data: crate::System::IntPtr) -> i32 = "UnmanagedWrite";
            inst fn UnmanagedWrite_IntPtr_i32_1(buffer: crate::System::IntPtr, length: i32) -> i32 = "UnmanagedWrite";
            static fn WriteZStream_DeflateStreamNative_SafeDeflateStreamHandle_IntPtr_i32_1(stream: __il::Gc<crate::System::IO::Compression::DeflateStreamNative_SafeDeflateStreamHandle>, buffer: crate::System::IntPtr, length: i32) -> i32 = "WriteZStream";
            inst fn WriteZStream_IntPtr_i32_0(buffer: crate::System::IntPtr, length: i32) = "WriteZStream";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+IO+Compression+DeflateStreamNative+SafeDeflateStreamHandle")]
cordl_type! {
    #[il2cpp("System.IO.Compression", "DeflateStreamNative/SafeDeflateStreamHandle", feature = "System+IO+Compression+DeflateStreamNative+SafeDeflateStreamHandle")]
    class DeflateStreamNative_SafeDeflateStreamHandle: crate::System::Runtime::InteropServices::SafeHandle {
        methods {
            ctor fn New();
            virtual(7) fn ReleaseHandle() -> bool;
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_IsInvalid() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+IO+Compression+DeflateStreamNative+UnmanagedReadOrWrite")]
cordl_type! {
    #[il2cpp("System.IO.Compression", "DeflateStreamNative/UnmanagedReadOrWrite", feature = "System+IO+Compression+DeflateStreamNative+UnmanagedReadOrWrite")]
    class DeflateStreamNative_UnmanagedReadOrWrite: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(buffer: crate::System::IntPtr, length: i32, data: crate::System::IntPtr) -> i32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
