use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+HandleRef")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "HandleRef", feature = "System+Runtime+InteropServices+HandleRef")]
    struct HandleRef {
        fields {
            pub _wrapper: __il::Gc<__il::Il2CppObject>,
            pub _handle: crate::System::IntPtr,
        }
        methods {
            inst fn _ctor(wrapper: __il::Gc<__il::Il2CppObject>, handle: crate::System::IntPtr) = ".ctor";
            inst fn get_Handle() -> crate::System::IntPtr;
        }
    }
}
