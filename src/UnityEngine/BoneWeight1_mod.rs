use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+BoneWeight1")]
cordl_type! {
    #[il2cpp("UnityEngine", "BoneWeight1", feature = "UnityEngine+BoneWeight1")]
    struct BoneWeight1 {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::BoneWeight1>,
        }
        fields {
            pub m_Weight: f32,
            pub m_BoneIndex: i32,
        }
        methods {
            inst fn Equals_BoneWeight1_1(other: crate::UnityEngine::BoneWeight1) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn get_boneIndex() -> i32;
            inst fn get_weight() -> f32;
        }
    }
}
