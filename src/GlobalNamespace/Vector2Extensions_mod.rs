use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Vector2Extensions")]
cordl_type! {
    #[il2cpp("", "Vector2Extensions", feature = "Vector2Extensions")]
    class Vector2Extensions: __il::Il2CppObject {
        methods {
            static fn Clamp_Rect1(value: crate::UnityEngine::Vector2, within: crate::UnityEngine::Rect) -> crate::UnityEngine::Vector2 = "Clamp";
            static fn Clamp_Vector2_Vector2_0(value: crate::UnityEngine::Vector2, min: crate::UnityEngine::Vector2, max: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2 = "Clamp";
            static fn Cross(a: crate::UnityEngine::Vector2, b: crate::UnityEngine::Vector2) -> f32;
            static fn SignedAngleToLine(vec: crate::UnityEngine::Vector2, line: crate::UnityEngine::Vector2) -> f32;
        }
    }
}
