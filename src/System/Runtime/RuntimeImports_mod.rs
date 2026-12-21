use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+RuntimeImports")]
cordl_type! {
    #[il2cpp("System.Runtime", "RuntimeImports", feature = "System+Runtime+RuntimeImports")]
    class RuntimeImports: __il::Il2CppObject {
        methods {
            static fn Memmove(dest: __il::Gc<__il::Il2CppObject>, src: __il::Gc<__il::Il2CppObject>, len: u32);
            static fn Memmove_wbarrier(dest: __il::Gc<__il::Il2CppObject>, src: __il::Gc<__il::Il2CppObject>, len: u32, type_handle: crate::System::IntPtr);
            static fn RhZeroMemory(b: __il::ByRefMut<u8>, byteLength: u64);
            static fn ZeroMemory(p: __il::Gc<__il::Il2CppObject>, byteLength: u32);
        }
    }
}
