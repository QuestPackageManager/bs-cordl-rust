use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+VectorHash")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "VectorHash", feature = "UnityEngine+ProBuilder+VectorHash")]
    class VectorHash: __il::Il2CppObject {
        consts {
            FltCompareResolution: f32 = 1000f32;
        }
        methods {
            static fn GetHashCode_Vector2_0(v: crate::UnityEngine::Vector2) -> i32 = "GetHashCode";
            static fn GetHashCode_Vector3_1(v: crate::UnityEngine::Vector3) -> i32 = "GetHashCode";
            static fn GetHashCode_Vector4_2(v: crate::UnityEngine::Vector4) -> i32 = "GetHashCode";
            static fn HashFloat(f: f32) -> i32;
        }
    }
}
