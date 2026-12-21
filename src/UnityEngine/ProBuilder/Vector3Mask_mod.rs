use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Vector3Mask")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "Vector3Mask", feature = "UnityEngine+ProBuilder+Vector3Mask")]
    struct Vector3Mask {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::ProBuilder::Vector3Mask>,
        }
        fields {
            pub m_Mask: u8,
        }
        consts {
            X: u8 = 1u8;
            Y: u8 = 2u8;
            Z: u8 = 4u8;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Vector3Mask0(other: crate::UnityEngine::ProBuilder::Vector3Mask) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Vector3_f32_0(v: crate::UnityEngine::Vector3, epsilon: f32) = ".ctor";
            inst fn _ctor_u8_1(mask: u8) = ".ctor";
            inst fn get_Item(i: i32) -> f32;
            inst fn get_active() -> i32;
            inst fn get_x() -> f32;
            inst fn get_y() -> f32;
            inst fn get_z() -> f32;
            static fn op_BitwiseAnd(left: crate::UnityEngine::ProBuilder::Vector3Mask, right: crate::UnityEngine::ProBuilder::Vector3Mask) -> crate::UnityEngine::ProBuilder::Vector3Mask;
            static fn op_BitwiseOr(left: crate::UnityEngine::ProBuilder::Vector3Mask, right: crate::UnityEngine::ProBuilder::Vector3Mask) -> crate::UnityEngine::ProBuilder::Vector3Mask;
            static fn op_Equality(left: crate::UnityEngine::ProBuilder::Vector3Mask, right: crate::UnityEngine::ProBuilder::Vector3Mask) -> bool;
            static fn op_ExclusiveOr(left: crate::UnityEngine::ProBuilder::Vector3Mask, right: crate::UnityEngine::ProBuilder::Vector3Mask) -> crate::UnityEngine::ProBuilder::Vector3Mask;
            static fn op_Explicit(v: crate::UnityEngine::Vector3) -> crate::UnityEngine::ProBuilder::Vector3Mask;
            static fn op_Implicit(mask: crate::UnityEngine::ProBuilder::Vector3Mask) -> crate::UnityEngine::Vector3;
            static fn op_Inequality(left: crate::UnityEngine::ProBuilder::Vector3Mask, right: crate::UnityEngine::ProBuilder::Vector3Mask) -> bool;
            static fn op_Multiply_Quaternion_Vector3Mask2(rotation: crate::UnityEngine::Quaternion, mask: crate::UnityEngine::ProBuilder::Vector3Mask) -> crate::UnityEngine::Vector3 = "op_Multiply";
            static fn op_Multiply_Vector3Mask_Vector3_1(mask: crate::UnityEngine::ProBuilder::Vector3Mask, value: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3 = "op_Multiply";
            static fn op_Multiply_Vector3Mask_f32_0(mask: crate::UnityEngine::ProBuilder::Vector3Mask, value: f32) -> crate::UnityEngine::Vector3 = "op_Multiply";
            inst fn set_Item(i: i32, value: f32);
        }
    }
}
