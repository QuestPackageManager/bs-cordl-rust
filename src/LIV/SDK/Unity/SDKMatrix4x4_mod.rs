use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LIV+SDK+Unity+SDKMatrix4x4")]
cordl_type! {
    #[il2cpp("LIV.SDK.Unity", "SDKMatrix4x4", feature = "LIV+SDK+Unity+SDKMatrix4x4")]
    struct SDKMatrix4x4 {
        fields {
            pub m00: f32,
            pub m01: f32,
            pub m02: f32,
            pub m03: f32,
            pub m10: f32,
            pub m11: f32,
            pub m12: f32,
            pub m13: f32,
            pub m20: f32,
            pub m21: f32,
            pub m22: f32,
            pub m23: f32,
            pub m30: f32,
            pub m31: f32,
            pub m32: f32,
            pub m33: f32,
        }
        methods {
            static fn Perspective(vFov: f32, aspect: f32, zNear: f32, zFar: f32) -> crate::LIV::SDK::Unity::SDKMatrix4x4;
            static fn Rotate(value: crate::LIV::SDK::Unity::SDKQuaternion) -> crate::LIV::SDK::Unity::SDKMatrix4x4;
            static fn Scale(value: crate::LIV::SDK::Unity::SDKVector3) -> crate::LIV::SDK::Unity::SDKMatrix4x4;
            static fn TRS(translation: crate::LIV::SDK::Unity::SDKVector3, rotation: crate::LIV::SDK::Unity::SDKQuaternion, scale: crate::LIV::SDK::Unity::SDKVector3) -> crate::LIV::SDK::Unity::SDKMatrix4x4;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn Translate(value: crate::LIV::SDK::Unity::SDKVector3) -> crate::LIV::SDK::Unity::SDKMatrix4x4;
            static fn get_identity() -> crate::LIV::SDK::Unity::SDKMatrix4x4;
            static fn op_Implicit_Matrix4x4_1(v: crate::UnityEngine::Matrix4x4) -> crate::LIV::SDK::Unity::SDKMatrix4x4 = "op_Implicit";
            static fn op_Implicit_SDKMatrix4x4_0(v: crate::LIV::SDK::Unity::SDKMatrix4x4) -> crate::UnityEngine::Matrix4x4 = "op_Implicit";
            static fn op_Multiply_SDKMatrix4x4_0(lhs: crate::LIV::SDK::Unity::SDKMatrix4x4, rhs: crate::LIV::SDK::Unity::SDKMatrix4x4) -> crate::LIV::SDK::Unity::SDKMatrix4x4 = "op_Multiply";
            static fn op_Multiply_SDKVector3_1(lhs: crate::LIV::SDK::Unity::SDKMatrix4x4, rhs: crate::LIV::SDK::Unity::SDKVector3) -> crate::LIV::SDK::Unity::SDKVector3 = "op_Multiply";
        }
    }
}
