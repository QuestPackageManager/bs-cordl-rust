use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+v128")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "v128", feature = "Unity+Burst+Intrinsics+v128")]
    struct v128, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<16, u64>,
        }
        methods {
            inst fn _ctor_f32_12(f: f32) = ".ctor";
            inst fn _ctor_f32_f32_f32_f32_13(a: f32, b: f32, c: f32, d: f32) = ".ctor";
            inst fn _ctor_f64_14(f: f64) = ".ctor";
            inst fn _ctor_f64_f64_15(a: f64, b: f64) = ".ctor";
            inst fn _ctor_i16_4(v: i16) = ".ctor";
            inst fn _ctor_i16_i16_i16_i16_i16_i16_i16_i16_5(a: i16, b: i16, c: i16, d: i16, e: i16, f: i16, g: i16, h: i16) = ".ctor";
            inst fn _ctor_i32_8(v: i32) = ".ctor";
            inst fn _ctor_i32_i32_i32_i32_9(a: i32, b: i32, c: i32, d: i32) = ".ctor";
            inst fn _ctor_i64_16(f: i64) = ".ctor";
            inst fn _ctor_i64_i64_17(a: i64, b: i64) = ".ctor";
            inst fn _ctor_i8_2(b: i8) = ".ctor";
            inst fn _ctor_i8_i8_i8_i8_i8_i8_i8_i8_i8_i8_i8_i8_i8_i8_i8_i8_3(a: i8, b: i8, c: i8, d: i8, e: i8, f: i8, g: i8, h: i8, i: i8, j: i8, k: i8, l: i8, m: i8, n: i8, o: i8, p: i8) = ".ctor";
            inst fn _ctor_u16_6(v: u16) = ".ctor";
            inst fn _ctor_u16_u16_u16_u16_u16_u16_u16_u16_7(a: u16, b: u16, c: u16, d: u16, e: u16, f: u16, g: u16, h: u16) = ".ctor";
            inst fn _ctor_u32_10(v: u32) = ".ctor";
            inst fn _ctor_u32_u32_u32_u32_11(a: u32, b: u32, c: u32, d: u32) = ".ctor";
            inst fn _ctor_u64_18(f: u64) = ".ctor";
            inst fn _ctor_u64_u64_19(a: u64, b: u64) = ".ctor";
            inst fn _ctor_u8_0(b: u8) = ".ctor";
            inst fn _ctor_u8_u8_u8_u8_u8_u8_u8_u8_u8_u8_u8_u8_u8_u8_u8_u8_1(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8, i: u8, j: u8, k: u8, l: u8, m: u8, n: u8, o: u8, p: u8) = ".ctor";
            inst fn _ctor_v64_v64_20(lo: crate::Unity::Burst::Intrinsics::v64, hi: crate::Unity::Burst::Intrinsics::v64) = ".ctor";
        }
    }
}
