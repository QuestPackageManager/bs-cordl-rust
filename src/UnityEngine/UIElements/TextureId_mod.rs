use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextureId")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextureId", feature = "UnityEngine+UIElements+TextureId")]
    struct TextureId {
        fields {
            pub m_Index: i32,
        }
        methods {
            inst fn ConvertToGpu() -> f32;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn IsValid() -> bool;
            inst fn _ctor(index: i32) = ".ctor";
            inst fn get_index() -> i32;
            static fn op_Equality(left: crate::UnityEngine::UIElements::TextureId, right: crate::UnityEngine::UIElements::TextureId) -> bool;
            static fn op_Inequality(left: crate::UnityEngine::UIElements::TextureId, right: crate::UnityEngine::UIElements::TextureId) -> bool;
        }
    }
}
