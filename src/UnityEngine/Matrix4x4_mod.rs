use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Matrix4x4")]
cordl_type! {
    #[il2cpp("UnityEngine", "Matrix4x4", feature = "UnityEngine+Matrix4x4")]
    struct Matrix4x4 {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Matrix4x4>,
            crate::System::IFormattable,
        }
        fields {
            pub m00: f32,
            pub m10: f32,
            pub m20: f32,
            pub m30: f32,
            pub m01: f32,
            pub m11: f32,
            pub m21: f32,
            pub m31: f32,
            pub m02: f32,
            pub m12: f32,
            pub m22: f32,
            pub m32: f32,
            pub m03: f32,
            pub m13: f32,
            pub m23: f32,
            pub m33: f32,
        }
        methods {
            inst fn DecomposeProjection() -> crate::UnityEngine::FrustumPlanes;
            static fn DecomposeProjection_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, ret: __il::ByRefMut<crate::UnityEngine::FrustumPlanes>);
            inst fn Equals_ByRef2(other: __il::ByRef<crate::UnityEngine::Matrix4x4>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Matrix4x4_1(other: crate::UnityEngine::Matrix4x4) -> bool = "Equals";
            static fn Frustum_FrustumPlanes1(fp: crate::UnityEngine::FrustumPlanes) -> crate::UnityEngine::Matrix4x4 = "Frustum";
            static fn Frustum_Injected(left: f32, right: f32, bottom: f32, top: f32, zNear: f32, zFar: f32, ret: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            static fn Frustum_f32_f32_f32_f32_f32_f32_0(left: f32, right: f32, bottom: f32, top: f32, zNear: f32, zFar: f32) -> crate::UnityEngine::Matrix4x4 = "Frustum";
            inst fn GetColumn(index: i32) -> crate::UnityEngine::Vector4;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetLossyScale() -> crate::UnityEngine::Vector3;
            static fn GetLossyScale_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn GetPosition() -> crate::UnityEngine::Vector3;
            inst fn GetRotation() -> crate::UnityEngine::Quaternion;
            static fn GetRotation_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, ret: __il::ByRefMut<crate::UnityEngine::Quaternion>);
            inst fn GetRow(index: i32) -> crate::UnityEngine::Vector4;
            static fn Internal_Inverse(m: __il::ByRef<crate::UnityEngine::Matrix4x4>) -> crate::UnityEngine::Matrix4x4;
            static fn Internal_Inverse3DAffine(input: __il::ByRef<crate::UnityEngine::Matrix4x4>, result: __il::ByRefMut<crate::UnityEngine::Matrix4x4>) -> bool;
            static fn Internal_Inverse_Injected(m: __il::ByRef<crate::UnityEngine::Matrix4x4>, ret: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            static fn Internal_LookAt(from: __il::ByRef<crate::UnityEngine::Vector3>, to: __il::ByRef<crate::UnityEngine::Vector3>, up: __il::ByRef<crate::UnityEngine::Vector3>) -> crate::UnityEngine::Matrix4x4;
            static fn Internal_LookAt_Injected(from: __il::ByRef<crate::UnityEngine::Vector3>, to: __il::ByRef<crate::UnityEngine::Vector3>, up: __il::ByRef<crate::UnityEngine::Vector3>, ret: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            static fn Internal_TRS(pos: __il::ByRef<crate::UnityEngine::Vector3>, q: __il::ByRef<crate::UnityEngine::Quaternion>, s: __il::ByRef<crate::UnityEngine::Vector3>) -> crate::UnityEngine::Matrix4x4;
            static fn Internal_TRS_Injected(pos: __il::ByRef<crate::UnityEngine::Vector3>, q: __il::ByRef<crate::UnityEngine::Quaternion>, s: __il::ByRef<crate::UnityEngine::Vector3>, ret: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            static fn Internal_Transpose(m: __il::ByRef<crate::UnityEngine::Matrix4x4>) -> crate::UnityEngine::Matrix4x4;
            static fn Internal_Transpose_Injected(m: __il::ByRef<crate::UnityEngine::Matrix4x4>, ret: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            static fn Inverse(m: crate::UnityEngine::Matrix4x4) -> crate::UnityEngine::Matrix4x4;
            static fn Inverse3DAffine_ByRef1(input: __il::ByRef<crate::UnityEngine::Matrix4x4>, result: __il::ByRefMut<crate::UnityEngine::Matrix4x4>) -> bool = "Inverse3DAffine";
            static fn Inverse3DAffine_Matrix4x4_0(input: crate::UnityEngine::Matrix4x4, result: __il::ByRefMut<crate::UnityEngine::Matrix4x4>) -> bool = "Inverse3DAffine";
            static fn LookAt(from: crate::UnityEngine::Vector3, to: crate::UnityEngine::Vector3, up: crate::UnityEngine::Vector3) -> crate::UnityEngine::Matrix4x4;
            inst fn MultiplyPoint(point: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            inst fn MultiplyPoint3x4(point: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            inst fn MultiplyVector(vector: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            static fn Ortho(left: f32, right: f32, bottom: f32, top: f32, zNear: f32, zFar: f32) -> crate::UnityEngine::Matrix4x4;
            static fn Ortho_Injected(left: f32, right: f32, bottom: f32, top: f32, zNear: f32, zFar: f32, ret: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            static fn Perspective(fov: f32, aspect: f32, zNear: f32, zFar: f32) -> crate::UnityEngine::Matrix4x4;
            static fn Perspective_Injected(fov: f32, aspect: f32, zNear: f32, zFar: f32, ret: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            static fn Rotate(q: crate::UnityEngine::Quaternion) -> crate::UnityEngine::Matrix4x4;
            static fn Scale(vector: crate::UnityEngine::Vector3) -> crate::UnityEngine::Matrix4x4;
            inst fn SetColumn(index: i32, column: crate::UnityEngine::Vector4);
            inst fn SetRow(index: i32, row: crate::UnityEngine::Vector4);
            static fn TRS(pos: crate::UnityEngine::Vector3, q: crate::UnityEngine::Quaternion, s: crate::UnityEngine::Vector3) -> crate::UnityEngine::Matrix4x4;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn Translate(vector: crate::UnityEngine::Vector3) -> crate::UnityEngine::Matrix4x4;
            inst fn _ctor(column0: crate::UnityEngine::Vector4, column1: crate::UnityEngine::Vector4, column2: crate::UnityEngine::Vector4, column3: crate::UnityEngine::Vector4) = ".ctor";
            inst fn get_Item_i32_0(row: i32, column: i32) -> f32 = "get_Item";
            inst fn get_Item_i32_1(index: i32) -> f32 = "get_Item";
            inst fn get_decomposeProjection() -> crate::UnityEngine::FrustumPlanes;
            static fn get_identity() -> crate::UnityEngine::Matrix4x4;
            inst fn get_inverse() -> crate::UnityEngine::Matrix4x4;
            inst fn get_lossyScale() -> crate::UnityEngine::Vector3;
            inst fn get_rotation() -> crate::UnityEngine::Quaternion;
            inst fn get_transpose() -> crate::UnityEngine::Matrix4x4;
            static fn get_zero() -> crate::UnityEngine::Matrix4x4;
            static fn op_Multiply_Matrix4x4_0(lhs: crate::UnityEngine::Matrix4x4, rhs: crate::UnityEngine::Matrix4x4) -> crate::UnityEngine::Matrix4x4 = "op_Multiply";
            static fn op_Multiply_Vector4_1(lhs: crate::UnityEngine::Matrix4x4, vector: crate::UnityEngine::Vector4) -> crate::UnityEngine::Vector4 = "op_Multiply";
            inst fn set_Item_f32_1(index: i32, value: f32) = "set_Item";
            inst fn set_Item_i32_f32_0(row: i32, column: i32, value: f32) = "set_Item";
        }
    }
}
