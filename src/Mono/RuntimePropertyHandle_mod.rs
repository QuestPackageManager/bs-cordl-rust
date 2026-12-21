use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+RuntimePropertyHandle")]
cordl_type! {
    #[il2cpp("Mono", "RuntimePropertyHandle", feature = "Mono+RuntimePropertyHandle")]
    struct RuntimePropertyHandle {
        fields {
            pub value: crate::System::IntPtr,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(v: crate::System::IntPtr) = ".ctor";
            inst fn get_Value() -> crate::System::IntPtr;
        }
    }
}
