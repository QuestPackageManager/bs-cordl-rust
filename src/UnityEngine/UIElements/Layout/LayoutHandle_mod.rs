use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutHandle")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutHandle", feature = "UnityEngine+UIElements+Layout+LayoutHandle")]
    struct LayoutHandle {
        fields {
            pub Index: i32,
            pub Version: i32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_LayoutHandle0(other: crate::UnityEngine::UIElements::Layout::LayoutHandle) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(index: i32, version: i32) = ".ctor";
            static fn get_Undefined() -> crate::UnityEngine::UIElements::Layout::LayoutHandle;
        }
    }
}
