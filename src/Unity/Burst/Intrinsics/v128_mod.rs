use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+v128")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "v128", feature = "Unity+Burst+Intrinsics+v128")]
    struct v128, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<16, u64>,
        }
        accessors {
            safe fn Byte0, set_Byte0: u8 = 0x0;
            safe fn Byte1, set_Byte1: u8 = 0x1;
            safe fn Byte2, set_Byte2: u8 = 0x2;
            safe fn Byte3, set_Byte3: u8 = 0x3;
            safe fn Byte4, set_Byte4: u8 = 0x4;
            safe fn Byte5, set_Byte5: u8 = 0x5;
            safe fn Byte6, set_Byte6: u8 = 0x6;
            safe fn Byte7, set_Byte7: u8 = 0x7;
            safe fn Byte8, set_Byte8: u8 = 0x8;
            safe fn Byte9, set_Byte9: u8 = 0x9;
            safe fn Byte10, set_Byte10: u8 = 0xa;
            safe fn Byte11, set_Byte11: u8 = 0xb;
            safe fn Byte12, set_Byte12: u8 = 0xc;
            safe fn Byte13, set_Byte13: u8 = 0xd;
            safe fn Byte14, set_Byte14: u8 = 0xe;
            safe fn Byte15, set_Byte15: u8 = 0xf;
            safe fn SByte0, set_SByte0: i8 = 0x0;
            safe fn SByte1, set_SByte1: i8 = 0x1;
            safe fn SByte2, set_SByte2: i8 = 0x2;
            safe fn SByte3, set_SByte3: i8 = 0x3;
            safe fn SByte4, set_SByte4: i8 = 0x4;
            safe fn SByte5, set_SByte5: i8 = 0x5;
            safe fn SByte6, set_SByte6: i8 = 0x6;
            safe fn SByte7, set_SByte7: i8 = 0x7;
            safe fn SByte8, set_SByte8: i8 = 0x8;
            safe fn SByte9, set_SByte9: i8 = 0x9;
            safe fn SByte10, set_SByte10: i8 = 0xa;
            safe fn SByte11, set_SByte11: i8 = 0xb;
            safe fn SByte12, set_SByte12: i8 = 0xc;
            safe fn SByte13, set_SByte13: i8 = 0xd;
            safe fn SByte14, set_SByte14: i8 = 0xe;
            safe fn SByte15, set_SByte15: i8 = 0xf;
            safe fn UShort0, set_UShort0: u16 = 0x0;
            safe fn UShort1, set_UShort1: u16 = 0x2;
            safe fn UShort2, set_UShort2: u16 = 0x4;
            safe fn UShort3, set_UShort3: u16 = 0x6;
            safe fn UShort4, set_UShort4: u16 = 0x8;
            safe fn UShort5, set_UShort5: u16 = 0xa;
            safe fn UShort6, set_UShort6: u16 = 0xc;
            safe fn UShort7, set_UShort7: u16 = 0xe;
            safe fn SShort0, set_SShort0: i16 = 0x0;
            safe fn SShort1, set_SShort1: i16 = 0x2;
            safe fn SShort2, set_SShort2: i16 = 0x4;
            safe fn SShort3, set_SShort3: i16 = 0x6;
            safe fn SShort4, set_SShort4: i16 = 0x8;
            safe fn SShort5, set_SShort5: i16 = 0xa;
            safe fn SShort6, set_SShort6: i16 = 0xc;
            safe fn SShort7, set_SShort7: i16 = 0xe;
            safe fn UInt0, set_UInt0: u32 = 0x0;
            safe fn UInt1, set_UInt1: u32 = 0x4;
            safe fn UInt2, set_UInt2: u32 = 0x8;
            safe fn UInt3, set_UInt3: u32 = 0xc;
            safe fn SInt0, set_SInt0: i32 = 0x0;
            safe fn SInt1, set_SInt1: i32 = 0x4;
            safe fn SInt2, set_SInt2: i32 = 0x8;
            safe fn SInt3, set_SInt3: i32 = 0xc;
            safe fn ULong0, set_ULong0: u64 = 0x0;
            safe fn ULong1, set_ULong1: u64 = 0x8;
            safe fn SLong0, set_SLong0: i64 = 0x0;
            safe fn SLong1, set_SLong1: i64 = 0x8;
            safe fn Float0, set_Float0: f32 = 0x0;
            safe fn Float1, set_Float1: f32 = 0x4;
            safe fn Float2, set_Float2: f32 = 0x8;
            safe fn Float3, set_Float3: f32 = 0xc;
            safe fn Double0, set_Double0: f64 = 0x0;
            safe fn Double1, set_Double1: f64 = 0x8;
            unsafe fn Lo64, set_Lo64: crate::Unity::Burst::Intrinsics::v64 = 0x0;
            unsafe fn Hi64, set_Hi64: crate::Unity::Burst::Intrinsics::v64 = 0x8;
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
