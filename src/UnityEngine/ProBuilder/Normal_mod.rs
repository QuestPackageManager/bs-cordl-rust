use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Normal")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "Normal", feature = "UnityEngine+ProBuilder+Normal")]
    struct Normal {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::ProBuilder::Normal>,
        }
        fields {
            pub _normal_k__BackingField: crate::UnityEngine::Vector3,
            pub _tangent_k__BackingField: crate::UnityEngine::Vector4,
            pub _bitangent_k__BackingField: crate::UnityEngine::Vector3,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Normal1(other: crate::UnityEngine::ProBuilder::Normal) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn get_bitangent() -> crate::UnityEngine::Vector3;
            inst fn get_normal() -> crate::UnityEngine::Vector3;
            inst fn get_tangent() -> crate::UnityEngine::Vector4;
            static fn op_Equality(a: crate::UnityEngine::ProBuilder::Normal, b: crate::UnityEngine::ProBuilder::Normal) -> bool;
            static fn op_Inequality(a: crate::UnityEngine::ProBuilder::Normal, b: crate::UnityEngine::ProBuilder::Normal) -> bool;
            inst fn set_bitangent(value: crate::UnityEngine::Vector3);
            inst fn set_normal(value: crate::UnityEngine::Vector3);
            inst fn set_tangent(value: crate::UnityEngine::Vector4);
        }
    }
}
