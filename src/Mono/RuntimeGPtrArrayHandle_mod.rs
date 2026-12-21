use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+RuntimeGPtrArrayHandle")]
cordl_type! {
    #[il2cpp("Mono", "RuntimeGPtrArrayHandle", feature = "Mono+RuntimeGPtrArrayHandle")]
    struct RuntimeGPtrArrayHandle {
        fields {
            pub value: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            static fn DestroyAndFree(h: __il::ByRefMut<crate::Mono::RuntimeGPtrArrayHandle>);
            static fn GPtrArrayFree(value: __il::Gc<__il::Il2CppObject>);
            inst fn Lookup(i: i32) -> crate::System::IntPtr;
            inst fn _ctor(ptr: crate::System::IntPtr) = ".ctor";
            inst fn get_Item(i: i32) -> crate::System::IntPtr;
            inst fn get_Length() -> i32;
        }
    }
}
