use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TransformData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TransformData", feature = "UnityEngine+UIElements+TransformData")]
    struct TransformData {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::TransformData>,
            crate::UnityEngine::UIElements::IStyleDataGroup_1<crate::UnityEngine::UIElements::TransformData>,
        }
        fields {
            pub rotate: crate::UnityEngine::UIElements::Rotate,
            pub scale: crate::UnityEngine::UIElements::Scale,
            pub transformOrigin: crate::UnityEngine::UIElements::TransformOrigin,
            pub translate: crate::UnityEngine::UIElements::Translate,
        }
        methods {
            inst fn Copy() -> crate::UnityEngine::UIElements::TransformData;
            inst fn CopyFrom(other: __il::ByRefMut<crate::UnityEngine::UIElements::TransformData>);
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_TransformData0(other: crate::UnityEngine::UIElements::TransformData) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::TransformData, rhs: crate::UnityEngine::UIElements::TransformData) -> bool;
        }
    }
}
