use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Vector2Mask")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "Vector2Mask", feature = "UnityEngine+ProBuilder+Vector2Mask")]
    struct Vector2Mask {
        fields {
            pub m_Mask: u8,
        }
        consts {
            X: u8 = 1u8;
            Y: u8 = 2u8;
        }
        methods {
            inst fn _ctor_Vector3_f32_0(v: crate::UnityEngine::Vector3, epsilon: f32) = ".ctor";
            inst fn _ctor_u8_1(mask: u8) = ".ctor";
            inst fn get_x() -> f32;
            inst fn get_y() -> f32;
            static fn op_BitwiseAnd(left: crate::UnityEngine::ProBuilder::Vector2Mask, right: crate::UnityEngine::ProBuilder::Vector2Mask) -> crate::UnityEngine::ProBuilder::Vector2Mask;
            static fn op_BitwiseOr(left: crate::UnityEngine::ProBuilder::Vector2Mask, right: crate::UnityEngine::ProBuilder::Vector2Mask) -> crate::UnityEngine::ProBuilder::Vector2Mask;
            static fn op_ExclusiveOr(left: crate::UnityEngine::ProBuilder::Vector2Mask, right: crate::UnityEngine::ProBuilder::Vector2Mask) -> crate::UnityEngine::ProBuilder::Vector2Mask;
            static fn op_Implicit_Vector2Mask0(mask: crate::UnityEngine::ProBuilder::Vector2Mask) -> crate::UnityEngine::Vector2 = "op_Implicit";
            static fn op_Implicit_Vector2_1(v: crate::UnityEngine::Vector2) -> crate::UnityEngine::ProBuilder::Vector2Mask = "op_Implicit";
            static fn op_Multiply(mask: crate::UnityEngine::ProBuilder::Vector2Mask, value: f32) -> crate::UnityEngine::Vector2;
        }
    }
}
