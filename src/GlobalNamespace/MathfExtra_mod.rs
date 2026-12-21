use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MathfExtra")]
cordl_type! {
    #[il2cpp("", "MathfExtra", feature = "MathfExtra")]
    class MathfExtra: __il::Il2CppObject {
        methods {
            static fn Approximately(a: f32, b: f32, precision: f32) -> bool;
            static fn ExponentialDecay(current: f32, target: f32, decay: f32, deltaTime: f32) -> f32;
            static fn MaxAbs(a: f32, b: f32) -> f32;
            static fn Repeat(t: i32, length: i32) -> i32;
            static fn Round_Vector4_1(value: crate::UnityEngine::Vector4, digits: i32) -> crate::UnityEngine::Vector4 = "Round";
            static fn Round_f32_0(value: f32, decimals: i32) -> f32 = "Round";
            static fn SafeDivide(numerator: f32, denominator: f32, fallback: f32) -> f32;
            static fn ShortestAngleDifference(from: f32, to: f32) -> f32;
            static fn _cordl_Mod_f32_f32_0(value: f32, _cordl_mod: f32) -> f32 = "Mod";
            static fn _cordl_Mod_i32_i32_1(value: i32, _cordl_mod: i32) -> i32 = "Mod";
        }
    }
}
