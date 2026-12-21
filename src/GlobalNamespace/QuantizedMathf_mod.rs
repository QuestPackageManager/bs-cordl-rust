use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_QuantizedMathf")]
cordl_type! {
    #[il2cpp("", "QuantizedMathf", feature = "QuantizedMathf")]
    class QuantizedMathf: __il::Il2CppObject {
        consts {
            kQuaternionSerializableEpsilon: f32 = 0.00006103888f32;
            kQuaternionSerializableScaleFactor: i32 = 16383i32;
            kVectorSerializableEpsilon: f32 = 0.001f32;
            kVectorSerializableScale: f32 = 1000f32;
            kVectorSerializableScaleInt: i32 = 1000i32;
        }
        methods {
            static fn Approximately_Pose_Pose4(a: crate::UnityEngine::Pose, b: crate::UnityEngine::Pose) -> bool = "Approximately";
            static fn Approximately_Quaternion_Quaternion0(a: crate::UnityEngine::Quaternion, b: crate::UnityEngine::Quaternion) -> bool = "Approximately";
            static fn Approximately_Vector3_Vector3_3(a: crate::UnityEngine::Vector3, b: crate::UnityEngine::Vector3) -> bool = "Approximately";
            static fn Approximately_f32_f32_f32_1(a: f32, b: f32, epsilon: f32) -> bool = "Approximately";
            static fn Approximately_i32_i32_i32_2(a: i32, b: i32, epsilon: i32) -> bool = "Approximately";
            static fn QuantizedVectorComponentToString(v: i32) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
