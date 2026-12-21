use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Mathf")]
cordl_type! {
    #[il2cpp("UnityEngine", "Mathf", feature = "UnityEngine+Mathf")]
    struct Mathf, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            static fn Abs_f32_0(f: f32) -> f32 = "Abs";
            static fn Abs_i32_1(value: i32) -> i32 = "Abs";
            static fn Acos(f: f32) -> f32;
            static fn Approximately(a: f32, b: f32) -> bool;
            static fn Asin(f: f32) -> f32;
            static fn Atan(f: f32) -> f32;
            static fn Atan2(y: f32, x: f32) -> f32;
            static fn Ceil(f: f32) -> f32;
            static fn CeilToInt(f: f32) -> i32;
            static fn Clamp01(value: f32) -> f32;
            static fn ClampToFloat(value: f64) -> f32;
            static fn ClampToInt(value: i64) -> i32;
            static fn ClampToUInt(value: i64) -> u32;
            static fn Clamp_f32_f32_f32_0(value: f32, min: f32, max: f32) -> f32 = "Clamp";
            static fn Clamp_i32_i32_i32_1(value: i32, min: i32, max: i32) -> i32 = "Clamp";
            static fn CorrelatedColorTemperatureToRGB(kelvin: f32) -> crate::UnityEngine::Color;
            static fn CorrelatedColorTemperatureToRGB_Injected(kelvin: f32, ret: __il::ByRefMut<crate::UnityEngine::Color>);
            static fn Cos(f: f32) -> f32;
            static fn DeltaAngle(current: f32, target: f32) -> f32;
            static fn DiscardLeastSignificantDecimal(v: f64) -> f64;
            static fn Exp(power: f32) -> f32;
            static fn FloatToHalf(val: f32) -> u16;
            static fn Floor(f: f32) -> f32;
            static fn FloorToInt(f: f32) -> i32;
            static fn GammaToLinearSpace(value: f32) -> f32;
            static fn GetNumberOfDecimalsForMinimumDifference(minDifference: f64) -> i32;
            static fn HalfToFloat(val: u16) -> f32;
            static fn InverseLerp(a: f32, b: f32, value: f32) -> f32;
            static fn IsPowerOfTwo(value: i32) -> bool;
            static fn Lerp(a: f32, b: f32, t: f32) -> f32;
            static fn LerpAngle(a: f32, b: f32, t: f32) -> f32;
            static fn LerpUnclamped(a: f32, b: f32, t: f32) -> f32;
            static fn LinearToGammaSpace(value: f32) -> f32;
            static fn Log10(f: f32) -> f32;
            static fn Log_f32_0(f: f32, p: f32) -> f32 = "Log";
            static fn Log_f32_1(f: f32) -> f32 = "Log";
            static fn Max_Il2CppArray1(values: __il::Gc<__il::Il2CppArray<f32>>) -> f32 = "Max";
            static fn Max_f32_f32_0(a: f32, b: f32) -> f32 = "Max";
            static fn Max_i32_i32_2(a: i32, b: i32) -> i32 = "Max";
            static fn Min_Il2CppArray1(values: __il::Gc<__il::Il2CppArray<f32>>) -> f32 = "Min";
            static fn Min_f32_f32_0(a: f32, b: f32) -> f32 = "Min";
            static fn Min_i32_i32_2(a: i32, b: i32) -> i32 = "Min";
            static fn MoveTowards(current: f32, target: f32, maxDelta: f32) -> f32;
            static fn NextPowerOfTwo(value: i32) -> i32;
            static fn PerlinNoise(x: f32, y: f32) -> f32;
            static fn Pow(f: f32, p: f32) -> f32;
            static fn Repeat(t: f32, length: f32) -> f32;
            static fn Round(f: f32) -> f32;
            static fn RoundBasedOnMinimumDifference(valueToRound: f64, minDifference: f64) -> f64;
            static fn RoundToInt(f: f32) -> i32;
            static fn Sign(f: f32) -> f32;
            static fn Sin(f: f32) -> f32;
            static fn SmoothDamp(current: f32, target: f32, currentVelocity: __il::ByRefMut<f32>, smoothTime: f32, maxSpeed: f32, deltaTime: f32) -> f32;
            static fn Sqrt(f: f32) -> f32;
            static fn Tan(f: f32) -> f32;
        }
    }
}
