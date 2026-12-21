use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SortingLayerRange")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SortingLayerRange", feature = "UnityEngine+Rendering+SortingLayerRange")]
    struct SortingLayerRange {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::SortingLayerRange>,
        }
        fields {
            pub m_LowerBound: i16,
            pub m_UpperBound: i16,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_SortingLayerRange0(other: crate::UnityEngine::Rendering::SortingLayerRange) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn get_all() -> crate::UnityEngine::Rendering::SortingLayerRange;
        }
    }
}
