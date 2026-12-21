use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Buffers+MemoryHandle")]
cordl_type! {
    #[il2cpp("System.Buffers", "MemoryHandle", feature = "System+Buffers+MemoryHandle")]
    struct MemoryHandle {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _pointer: __il::Gc<__il::Il2CppObject>,
            pub _handle: crate::System::Runtime::InteropServices::GCHandle,
            pub _pinnable: __il::Gc<crate::System::Buffers::IPinnable>,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(pointer: __il::Gc<__il::Il2CppObject>, handle: crate::System::Runtime::InteropServices::GCHandle, pinnable: __il::Gc<crate::System::Buffers::IPinnable>) = ".ctor";
            inst fn get_Pointer() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
