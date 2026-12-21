use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+PinnedBufferMemoryStream")]
cordl_type! {
    #[il2cpp("System.IO", "PinnedBufferMemoryStream", feature = "System+IO+PinnedBufferMemoryStream")]
    class PinnedBufferMemoryStream: crate::System::IO::UnmanagedMemoryStream {
        fields {
            pub _array: __il::Gc<__il::Il2CppArray<u8>>,
            pub _pinningHandle: crate::System::Runtime::InteropServices::GCHandle,
        }
        methods {
            virtual(22) fn Dispose(disposing: bool);
            virtual(1) fn Finalize();
            ctor fn New(array: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(36) fn Read(buffer: crate::System::Span_1<u8>) -> i32;
            virtual(39) fn Write(buffer: crate::System::ReadOnlySpan_1<u8>);
            inst fn _ctor(array: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
