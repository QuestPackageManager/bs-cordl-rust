use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LIV+SDK+Unity+SDKVector3")]
cordl_type! {
    #[il2cpp("LIV.SDK.Unity", "SDKVector3", feature = "LIV+SDK+Unity+SDKVector3")]
    struct SDKVector3 {
        fields {
            pub x: f32,
            pub y: f32,
            pub z: f32,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn get_forward() -> crate::LIV::SDK::Unity::SDKVector3;
            static fn get_one() -> crate::LIV::SDK::Unity::SDKVector3;
            static fn get_right() -> crate::LIV::SDK::Unity::SDKVector3;
            static fn get_up() -> crate::LIV::SDK::Unity::SDKVector3;
            static fn get_zero() -> crate::LIV::SDK::Unity::SDKVector3;
            static fn op_Addition(lhs: crate::LIV::SDK::Unity::SDKVector3, rhs: crate::LIV::SDK::Unity::SDKVector3) -> crate::LIV::SDK::Unity::SDKVector3;
            static fn op_Implicit_SDKVector3_0(v: crate::LIV::SDK::Unity::SDKVector3) -> crate::UnityEngine::Vector3 = "op_Implicit";
            static fn op_Implicit_Vector3_1(v: crate::UnityEngine::Vector3) -> crate::LIV::SDK::Unity::SDKVector3 = "op_Implicit";
            static fn op_Multiply_SDKVector3_0(lhs: crate::LIV::SDK::Unity::SDKVector3, rhs: crate::LIV::SDK::Unity::SDKVector3) -> crate::LIV::SDK::Unity::SDKVector3 = "op_Multiply";
            static fn op_Multiply_f32_1(lhs: crate::LIV::SDK::Unity::SDKVector3, rhs: f32) -> crate::LIV::SDK::Unity::SDKVector3 = "op_Multiply";
            static fn op_Subtraction(lhs: crate::LIV::SDK::Unity::SDKVector3, rhs: crate::LIV::SDK::Unity::SDKVector3) -> crate::LIV::SDK::Unity::SDKVector3;
        }
    }
}
