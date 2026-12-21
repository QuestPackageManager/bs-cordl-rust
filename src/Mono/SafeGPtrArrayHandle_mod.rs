use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+SafeGPtrArrayHandle")]
cordl_type! {
    #[il2cpp("Mono", "SafeGPtrArrayHandle", feature = "Mono+SafeGPtrArrayHandle")]
    struct SafeGPtrArrayHandle {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub handle: crate::Mono::RuntimeGPtrArrayHandle,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(ptr: crate::System::IntPtr) = ".ctor";
            inst fn get_Item(i: i32) -> crate::System::IntPtr;
            inst fn get_Length() -> i32;
        }
    }
}
