use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+NumberHelpers")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "NumberHelpers", feature = "UnityEngine+InputSystem+Utilities+NumberHelpers")]
    class NumberHelpers: __il::Il2CppObject {
        methods {
            static fn AlignToMultipleOf_i32_i32_0(number: i32, alignment: i32) -> i32 = "AlignToMultipleOf";
            static fn AlignToMultipleOf_i64_i64_1(number: i64, alignment: i64) -> i64 = "AlignToMultipleOf";
            static fn AlignToMultipleOf_u32_u32_2(number: u32, alignment: u32) -> u32 = "AlignToMultipleOf";
            static fn Approximately(a: f64, b: f64) -> bool;
            static fn IntToNormalizedFloat(value: i32, minValue: i32, maxValue: i32) -> f32;
            static fn NormalizedFloatToInt(value: f32, intMinValue: i32, intMaxValue: i32) -> i32;
            static fn NormalizedFloatToUInt(value: f32, uintMinValue: u32, uintMaxValue: u32) -> u32;
            static fn RemapUIntBitsToNormalizeFloatToUIntBits(value: u32, inBitSize: u32, outBitSize: u32) -> u32;
            static fn UIntToNormalizedFloat(value: u32, minValue: u32, maxValue: u32) -> f32;
        }
    }
}
