use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LIV+SDK+Unity+SDKQuaternion")]
cordl_type! {
    #[il2cpp("LIV.SDK.Unity", "SDKQuaternion", feature = "LIV+SDK+Unity+SDKQuaternion")]
    struct SDKQuaternion {
        fields {
            pub x: f32,
            pub y: f32,
            pub z: f32,
            pub w: f32,
        }
        methods {
            static fn Euler(pitch: f32, yaw: f32, roll: f32) -> crate::LIV::SDK::Unity::SDKQuaternion;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn get_identity() -> crate::LIV::SDK::Unity::SDKQuaternion;
            static fn op_Implicit_Quaternion1(v: crate::UnityEngine::Quaternion) -> crate::LIV::SDK::Unity::SDKQuaternion = "op_Implicit";
            static fn op_Implicit_SDKQuaternion0(v: crate::LIV::SDK::Unity::SDKQuaternion) -> crate::UnityEngine::Quaternion = "op_Implicit";
            static fn op_Multiply_SDKQuaternion0(lhs: crate::LIV::SDK::Unity::SDKQuaternion, rhs: crate::LIV::SDK::Unity::SDKQuaternion) -> crate::LIV::SDK::Unity::SDKQuaternion = "op_Multiply";
            static fn op_Multiply_SDKVector3_1(lhs: crate::LIV::SDK::Unity::SDKQuaternion, rhs: crate::LIV::SDK::Unity::SDKVector3) -> crate::LIV::SDK::Unity::SDKVector3 = "op_Multiply";
        }
    }
}
