use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Math")]
cordl_type! {
    #[il2cpp("System", "Math", feature = "System+Math")]
    class Math: __il::Il2CppObject {
        methods {
            static fn Abs_Decimal2(value: crate::System::Decimal) -> crate::System::Decimal = "Abs";
            static fn Abs_f32_4(value: f32) -> f32 = "Abs";
            static fn Abs_f64_3(value: f64) -> f64 = "Abs";
            static fn Abs_i32_0(value: i32) -> i32 = "Abs";
            static fn Abs_i64_1(value: i64) -> i64 = "Abs";
            static fn Acos(d: f64) -> f64;
            static fn Asin(d: f64) -> f64;
            static fn Atan(d: f64) -> f64;
            static fn Atan2(y: f64, x: f64) -> f64;
            static fn Ceiling(a: f64) -> f64;
            static fn Clamp_f32_f32_f32_1(value: f32, min: f32, max: f32) -> f32 = "Clamp";
            static fn Clamp_i32_i32_i32_0(value: i32, min: i32, max: i32) -> i32 = "Clamp";
            static fn Cos(d: f64) -> f64;
            static fn Cosh(value: f64) -> f64;
            static fn DivRem(a: i32, b: i32, result: __il::ByRefMut<i32>) -> i32;
            static fn Exp(d: f64) -> f64;
            static fn Floor(d: f64) -> f64;
            static fn Log10(d: f64) -> f64;
            static fn Log_f64_0(a: f64, newBase: f64) -> f64 = "Log";
            static fn Log_f64_1(d: f64) -> f64 = "Log";
            static fn Max_Decimal_Decimal1(val1: crate::System::Decimal, val2: crate::System::Decimal) -> crate::System::Decimal = "Max";
            static fn Max_f32_f32_7(val1: f32, val2: f32) -> f32 = "Max";
            static fn Max_f64_f64_2(val1: f64, val2: f64) -> f64 = "Max";
            static fn Max_i16_i16_3(val1: i16, val2: i16) -> i16 = "Max";
            static fn Max_i32_i32_4(val1: i32, val2: i32) -> i32 = "Max";
            static fn Max_i64_i64_5(val1: i64, val2: i64) -> i64 = "Max";
            static fn Max_i8_i8_6(val1: i8, val2: i8) -> i8 = "Max";
            static fn Max_u16_u16_8(val1: u16, val2: u16) -> u16 = "Max";
            static fn Max_u32_u32_9(val1: u32, val2: u32) -> u32 = "Max";
            static fn Max_u64_u64_10(val1: u64, val2: u64) -> u64 = "Max";
            static fn Max_u8_u8_0(val1: u8, val2: u8) -> u8 = "Max";
            static fn Min_Decimal_Decimal1(val1: crate::System::Decimal, val2: crate::System::Decimal) -> crate::System::Decimal = "Min";
            static fn Min_f32_f32_7(val1: f32, val2: f32) -> f32 = "Min";
            static fn Min_f64_f64_2(val1: f64, val2: f64) -> f64 = "Min";
            static fn Min_i16_i16_3(val1: i16, val2: i16) -> i16 = "Min";
            static fn Min_i32_i32_4(val1: i32, val2: i32) -> i32 = "Min";
            static fn Min_i64_i64_5(val1: i64, val2: i64) -> i64 = "Min";
            static fn Min_i8_i8_6(val1: i8, val2: i8) -> i8 = "Min";
            static fn Min_u16_u16_8(val1: u16, val2: u16) -> u16 = "Min";
            static fn Min_u32_u32_9(val1: u32, val2: u32) -> u32 = "Min";
            static fn Min_u64_u64_10(val1: u64, val2: u64) -> u64 = "Min";
            static fn Min_u8_u8_0(val1: u8, val2: u8) -> u8 = "Min";
            static fn ModF(x: f64, intptr: __il::Gc<__il::Il2CppObject>) -> f64;
            static fn Pow(x: f64, y: f64) -> f64;
            static fn Round_Decimal0(d: crate::System::Decimal) -> crate::System::Decimal = "Round";
            static fn Round_f64_1(a: f64) -> f64 = "Round";
            static fn Round_f64_MidpointRounding3(value: f64, mode: crate::System::MidpointRounding) -> f64 = "Round";
            static fn Round_f64_i32_2(value: f64, digits: i32) -> f64 = "Round";
            static fn Round_f64_i32_MidpointRounding4(value: f64, digits: i32, mode: crate::System::MidpointRounding) -> f64 = "Round";
            static fn Sign_f64_0(value: f64) -> i32 = "Sign";
            static fn Sign_i32_1(value: i32) -> i32 = "Sign";
            static fn Sign_i64_2(value: i64) -> i32 = "Sign";
            static fn Sin(a: f64) -> f64;
            static fn Sinh(value: f64) -> f64;
            static fn Sqrt(d: f64) -> f64;
            static fn Tan(a: f64) -> f64;
            static fn Tanh(value: f64) -> f64;
            static fn ThrowAbsOverflow();
            static fn ThrowMinMaxException<T>(min: T, max: T);
            static fn Truncate_Decimal0(d: crate::System::Decimal) -> crate::System::Decimal = "Truncate";
            static fn Truncate_f64_1(d: f64) -> f64 = "Truncate";
        }
    }
}
