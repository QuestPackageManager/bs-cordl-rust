use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+BoneWeight")]
cordl_type! {
    #[il2cpp("UnityEngine", "BoneWeight", feature = "UnityEngine+BoneWeight")]
    struct BoneWeight {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::BoneWeight>,
        }
        fields {
            pub m_Weight0: f32,
            pub m_Weight1: f32,
            pub m_Weight2: f32,
            pub m_Weight3: f32,
            pub m_BoneIndex0: i32,
            pub m_BoneIndex1: i32,
            pub m_BoneIndex2: i32,
            pub m_BoneIndex3: i32,
        }
        methods {
            inst fn Equals_BoneWeight1(other: crate::UnityEngine::BoneWeight) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn get_boneIndex0() -> i32;
            inst fn get_boneIndex1() -> i32;
            inst fn get_boneIndex2() -> i32;
            inst fn get_boneIndex3() -> i32;
            inst fn get_weight0() -> f32;
            inst fn get_weight1() -> f32;
            inst fn get_weight2() -> f32;
            inst fn get_weight3() -> f32;
            inst fn set_boneIndex0(value: i32);
            inst fn set_boneIndex1(value: i32);
            inst fn set_boneIndex2(value: i32);
            inst fn set_boneIndex3(value: i32);
            inst fn set_weight0(value: f32);
            inst fn set_weight1(value: f32);
            inst fn set_weight2(value: f32);
            inst fn set_weight3(value: f32);
        }
    }
}
