use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+BurstString")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstString", feature = "Unity+Burst+BurstString")]
    class BurstString: __il::Il2CppObject {
        consts {
            DoubleNumberBufferLength: i32 = 18i32;
            DoublePrecision: i32 = 17i32;
            DoublePrecisionCustomFormat: i32 = 15i32;
            SingleNumberBufferLength: i32 = 10i32;
            SinglePrecision: i32 = 9i32;
            SinglePrecisionCustomFormat: i32 = 7i32;
        }
        types {
            #[cfg(feature = "Unity+Burst+BurstString+CutoffMode")]
            pub CutoffMode = crate::Unity::Burst::BurstString_CutoffMode;
            #[cfg(feature = "Unity+Burst+BurstString+FormatOptions")]
            pub FormatOptions = crate::Unity::Burst::BurstString_FormatOptions;
            #[cfg(feature = "Unity+Burst+BurstString+NumberBuffer")]
            pub NumberBuffer = crate::Unity::Burst::BurstString_NumberBuffer;
            #[cfg(feature = "Unity+Burst+BurstString+NumberBufferKind")]
            pub NumberBufferKind = crate::Unity::Burst::BurstString_NumberBufferKind;
            #[cfg(feature = "Unity+Burst+BurstString+NumberFormatKind")]
            pub NumberFormatKind = crate::Unity::Burst::BurstString_NumberFormatKind;
            #[cfg(feature = "Unity+Burst+BurstString+PreserveAttribute")]
            pub PreserveAttribute = crate::Unity::Burst::BurstString_PreserveAttribute;
            #[cfg(feature = "Unity+Burst+BurstString+PrintFloatFormat")]
            pub PrintFloatFormat = crate::Unity::Burst::BurstString_PrintFloatFormat;
            #[cfg(feature = "Unity+Burst+BurstString+tBigInt")]
            pub tBigInt = crate::Unity::Burst::BurstString_tBigInt;
            #[cfg(feature = "Unity+Burst+BurstString+tFloatUnion32")]
            pub tFloatUnion32 = crate::Unity::Burst::BurstString_tFloatUnion32;
            #[cfg(feature = "Unity+Burst+BurstString+tFloatUnion64")]
            pub tFloatUnion64 = crate::Unity::Burst::BurstString_tFloatUnion64;
        }
        methods {
            static fn AlignLeft(dest: __il::Gc<__il::Il2CppObject>, destIndex: __il::ByRefMut<i32>, destLength: i32, align: i32, length: i32) -> bool;
            static fn AlignRight(dest: __il::Gc<__il::Il2CppObject>, destIndex: __il::ByRefMut<i32>, destLength: i32, align: i32, length: i32) -> bool;
            static fn BigInt_Add(pResult: __il::ByRefMut<crate::Unity::Burst::BurstString_tBigInt>, lhs: __il::ByRef<crate::Unity::Burst::BurstString_tBigInt>, rhs: __il::ByRef<crate::Unity::Burst::BurstString_tBigInt>);
            static fn BigInt_Add_internal(pResult: __il::ByRefMut<crate::Unity::Burst::BurstString_tBigInt>, pLarge: __il::ByRef<crate::Unity::Burst::BurstString_tBigInt>, pSmall: __il::ByRef<crate::Unity::Burst::BurstString_tBigInt>);
            static fn BigInt_Compare(lhs: __il::ByRef<crate::Unity::Burst::BurstString_tBigInt>, rhs: __il::ByRef<crate::Unity::Burst::BurstString_tBigInt>) -> i32;
            static fn BigInt_DivideWithRemainder_MaxQuotient9(pDividend: __il::ByRefMut<crate::Unity::Burst::BurstString_tBigInt>, divisor: __il::ByRef<crate::Unity::Burst::BurstString_tBigInt>) -> u32;
            static fn BigInt_Multiply10(pResult: __il::ByRefMut<crate::Unity::Burst::BurstString_tBigInt>);
            static fn BigInt_Multiply2_ByRef0(pResult: __il::ByRefMut<crate::Unity::Burst::BurstString_tBigInt>, input: __il::ByRef<crate::Unity::Burst::BurstString_tBigInt>) = "BigInt_Multiply2";
            static fn BigInt_Multiply2_ByRefMut1(pResult: __il::ByRefMut<crate::Unity::Burst::BurstString_tBigInt>) = "BigInt_Multiply2";
            static fn BigInt_MultiplyPow10(pResult: __il::ByRefMut<crate::Unity::Burst::BurstString_tBigInt>, input: __il::ByRef<crate::Unity::Burst::BurstString_tBigInt>, exponent: u32);
            static fn BigInt_Multiply_ByRef0(pResult: __il::ByRefMut<crate::Unity::Burst::BurstString_tBigInt>, lhs: __il::ByRef<crate::Unity::Burst::BurstString_tBigInt>, rhs: __il::ByRef<crate::Unity::Burst::BurstString_tBigInt>) = "BigInt_Multiply";
            static fn BigInt_Multiply_internal(pResult: __il::ByRefMut<crate::Unity::Burst::BurstString_tBigInt>, pLarge: __il::ByRef<crate::Unity::Burst::BurstString_tBigInt>, pSmall: __il::ByRef<crate::Unity::Burst::BurstString_tBigInt>);
            static fn BigInt_Multiply_u32_1(pResult: __il::ByRefMut<crate::Unity::Burst::BurstString_tBigInt>, lhs: __il::ByRef<crate::Unity::Burst::BurstString_tBigInt>, rhs: u32) = "BigInt_Multiply";
            static fn BigInt_Pow10(pResult: __il::ByRefMut<crate::Unity::Burst::BurstString_tBigInt>, exponent: u32);
            static fn BigInt_Pow2(pResult: __il::ByRefMut<crate::Unity::Burst::BurstString_tBigInt>, exponent: u32);
            static fn BigInt_ShiftLeft(pResult: __il::ByRefMut<crate::Unity::Burst::BurstString_tBigInt>, shift: u32);
            static fn ConvertDoubleToString(dest: __il::Gc<__il::Il2CppObject>, destIndex: __il::ByRefMut<i32>, destLength: i32, value: f64, formatOptions: crate::Unity::Burst::BurstString_FormatOptions);
            static fn ConvertFloatToString(dest: __il::Gc<__il::Il2CppObject>, destIndex: __il::ByRefMut<i32>, destLength: i32, value: f32, formatOptions: crate::Unity::Burst::BurstString_FormatOptions);
            static fn ConvertIntegerToString(dest: __il::Gc<__il::Il2CppObject>, destIndex: __il::ByRefMut<i32>, destLength: i32, value: i64, options: crate::Unity::Burst::BurstString_FormatOptions);
            static fn ConvertUnsignedIntegerToString(dest: __il::Gc<__il::Il2CppObject>, destIndex: __il::ByRefMut<i32>, destLength: i32, value: u64, options: crate::Unity::Burst::BurstString_FormatOptions);
            static fn CopyFixedString(dest: __il::Gc<__il::Il2CppObject>, destLength: i32, src: __il::Gc<__il::Il2CppObject>, srcLength: i32);
            static fn Dragon4(mantissa: u64, exponent: i32, mantissaHighBitIdx: u32, hasUnequalMargins: bool, cutoffMode: crate::Unity::Burst::BurstString_CutoffMode, cutoffNumber: u32, pOutBuffer: __il::Gc<__il::Il2CppObject>, bufferSize: u32, pOutExponent: __il::ByRefMut<i32>) -> u32;
            static fn FormatDecimalOrHexadecimal(dest: __il::Gc<__il::Il2CppObject>, destIndex: __il::ByRefMut<i32>, destLength: i32, number: __il::ByRefMut<crate::Unity::Burst::BurstString_NumberBuffer>, zeroPadding: i32, outputPositiveSign: bool);
            static fn FormatGeneral(dest: __il::Gc<__il::Il2CppObject>, destIndex: __il::ByRefMut<i32>, destLength: i32, number: __il::ByRefMut<crate::Unity::Burst::BurstString_NumberBuffer>, nMaxDigits: i32, expChar: u8);
            static fn FormatInfinityNaN(dest: __il::Gc<__il::Il2CppObject>, destIndex: __il::ByRefMut<i32>, destLength: i32, mantissa: u64, isNegative: bool, formatOptions: crate::Unity::Burst::BurstString_FormatOptions);
            static fn FormatNumber(dest: __il::Gc<__il::Il2CppObject>, destIndex: __il::ByRefMut<i32>, destLength: i32, number: __il::ByRefMut<crate::Unity::Burst::BurstString_NumberBuffer>, nMaxDigits: i32, options: crate::Unity::Burst::BurstString_FormatOptions);
            static fn FormatPositional(pOutBuffer: __il::Gc<__il::Il2CppObject>, bufferSize: u32, mantissa: u64, exponent: i32, mantissaHighBitIdx: u32, hasUnequalMargins: bool, precision: i32) -> i32;
            static fn FormatScientific(pOutBuffer: __il::Gc<__il::Il2CppObject>, bufferSize: u32, mantissa: u64, exponent: i32, mantissaHighBitIdx: u32, hasUnequalMargins: bool, precision: i32) -> i32;
            static fn Format_Il2CppChar4(dest: __il::Gc<__il::Il2CppObject>, destIndex: __il::ByRefMut<i32>, destLength: i32, value: __il::Il2CppChar, formatOptionsRaw: i32) = "Format";
            static fn Format_Il2CppObject_i32_0(dest: __il::Gc<__il::Il2CppObject>, destIndex: __il::ByRefMut<i32>, destLength: i32, src: __il::Gc<__il::Il2CppObject>, srcLength: i32, formatOptionsRaw: i32) = "Format";
            static fn Format__cordl_bool3(dest: __il::Gc<__il::Il2CppObject>, destIndex: __il::ByRefMut<i32>, destLength: i32, value: bool, formatOptionsRaw: i32) = "Format";
            static fn Format_f32_1(dest: __il::Gc<__il::Il2CppObject>, destIndex: __il::ByRefMut<i32>, destLength: i32, value: f32, formatOptionsRaw: i32) = "Format";
            static fn Format_f64_2(dest: __il::Gc<__il::Il2CppObject>, destIndex: __il::ByRefMut<i32>, destLength: i32, value: f64, formatOptionsRaw: i32) = "Format";
            static fn Format_i16_10(dest: __il::Gc<__il::Il2CppObject>, destIndex: __il::ByRefMut<i32>, destLength: i32, value: i16, formatOptionsRaw: i32) = "Format";
            static fn Format_i32_11(dest: __il::Gc<__il::Il2CppObject>, destIndex: __il::ByRefMut<i32>, destLength: i32, value: i32, formatOptionsRaw: i32) = "Format";
            static fn Format_i64_12(dest: __il::Gc<__il::Il2CppObject>, destIndex: __il::ByRefMut<i32>, destLength: i32, value: i64, formatOptionsRaw: i32) = "Format";
            static fn Format_i8_9(dest: __il::Gc<__il::Il2CppObject>, destIndex: __il::ByRefMut<i32>, destLength: i32, value: i8, formatOptionsRaw: i32) = "Format";
            static fn Format_u16_6(dest: __il::Gc<__il::Il2CppObject>, destIndex: __il::ByRefMut<i32>, destLength: i32, value: u16, formatOptionsRaw: i32) = "Format";
            static fn Format_u32_7(dest: __il::Gc<__il::Il2CppObject>, destIndex: __il::ByRefMut<i32>, destLength: i32, value: u32, formatOptionsRaw: i32) = "Format";
            static fn Format_u64_8(dest: __il::Gc<__il::Il2CppObject>, destIndex: __il::ByRefMut<i32>, destLength: i32, value: u64, formatOptionsRaw: i32) = "Format";
            static fn Format_u8_5(dest: __il::Gc<__il::Il2CppObject>, destIndex: __il::ByRefMut<i32>, destLength: i32, value: u8, formatOptionsRaw: i32) = "Format";
            static fn GetLengthForFormatGeneral(number: __il::ByRefMut<crate::Unity::Burst::BurstString_NumberBuffer>, nMaxDigits: i32) -> i32;
            static fn GetLengthIntegerToString(value: i64, basis: i32, zeroPadding: i32) -> i32;
            static fn LogBase2(val: u32) -> u32;
            static fn OptsSplit(fullFormat: __il::Gc<__il::Il2CppString>, padding: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, format: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            static fn ParseFormatToFormatOptions(fullFormat: __il::Gc<__il::Il2CppString>) -> crate::Unity::Burst::BurstString_FormatOptions;
            static fn RoundNumber(number: __il::ByRefMut<crate::Unity::Burst::BurstString_NumberBuffer>, pos: i32, isCorrectlyRounded: bool);
            static fn ShouldRoundUp(dig: __il::Gc<__il::Il2CppObject>, i: i32, isCorrectlyRounded: bool) -> bool;
            static fn ValueToIntegerChar(value: i32, uppercase: bool) -> u8;
            static fn g_PowerOf10_Big(i: i32) -> crate::Unity::Burst::BurstString_tBigInt;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+BurstString+CutoffMode")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstString/CutoffMode")]
    enum BurstString_CutoffMode: i32 {
        Unique = 0i32,
        TotalLength = 1i32,
        FractionLength = 2i32,
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+BurstString+FormatOptions")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstString/FormatOptions", feature = "Unity+Burst+BurstString+FormatOptions")]
    struct BurstString_FormatOptions {
        fields {
            pub Kind: crate::Unity::Burst::BurstString_NumberFormatKind,
            pub AlignAndSize: i8,
            pub Specifier: u8,
            pub Lowercase: bool,
        }
        methods {
            inst fn EncodeToRaw() -> i32;
            inst fn GetBase() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(kind: crate::Unity::Burst::BurstString_NumberFormatKind, alignAndSize: i8, specifier: u8, lowercase: bool) = ".ctor";
            inst fn get_Uppercase() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+BurstString+NumberBuffer")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstString/NumberBuffer", feature = "Unity+Burst+BurstString+NumberBuffer")]
    struct BurstString_NumberBuffer {
        fields {
            pub _buffer: __il::Gc<__il::Il2CppObject>,
            pub Kind: crate::Unity::Burst::BurstString_NumberBufferKind,
            pub DigitsCount: i32,
            pub Scale: i32,
            pub IsNegative: bool,
        }
        methods {
            inst fn GetDigitsPointer() -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor(kind: crate::Unity::Burst::BurstString_NumberBufferKind, buffer: __il::Gc<__il::Il2CppObject>, digitsCount: i32, scale: i32, isNegative: bool) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+BurstString+NumberBufferKind")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstString/NumberBufferKind")]
    enum BurstString_NumberBufferKind: i32 {
        Integer = 0i32,
        Float = 1i32,
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+BurstString+NumberFormatKind")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstString/NumberFormatKind")]
    enum BurstString_NumberFormatKind: u8 {
        General = 0u8,
        Decimal = 1u8,
        DecimalForceSigned = 2u8,
        Hexadecimal = 3u8,
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+BurstString+PreserveAttribute")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstString/PreserveAttribute", feature = "Unity+Burst+BurstString+PreserveAttribute")]
    class BurstString_PreserveAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+BurstString+PrintFloatFormat")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstString/PrintFloatFormat")]
    enum BurstString_PrintFloatFormat: i32 {
        Positional = 0i32,
        Scientific = 1i32,
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+BurstString+tBigInt")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstString/tBigInt", feature = "Unity+Burst+BurstString+tBigInt")]
    struct BurstString_tBigInt {
        fields {
            pub m_length: i32,
            pub m_blocks: crate::Unity::Burst::BurstString_tBigInt__m_blocks_e__FixedBuffer,
        }
        consts {
            c_BigInt_MaxBlocks: i32 = 35i32;
        }
        types {
            #[cfg(feature = "Unity+Burst+BurstString+tBigInt+_m_blocks_e__FixedBuffer")]
            pub _m_blocks_e__FixedBuffer = crate::Unity::Burst::BurstString_tBigInt__m_blocks_e__FixedBuffer;
        }
        methods {
            inst fn GetBlock(idx: i32) -> u32;
            inst fn GetLength() -> i32;
            inst fn GetU32() -> u32;
            inst fn IsZero() -> bool;
            inst fn SetU32(val: u32);
            inst fn SetU64(val: u64);
            inst fn SetZero();
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+BurstString+tBigInt+_m_blocks_e__FixedBuffer")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstString/tBigInt/<m_blocks>e__FixedBuffer", feature = "Unity+Burst+BurstString+tBigInt+_m_blocks_e__FixedBuffer")]
    struct BurstString_tBigInt__m_blocks_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u32,
            __cordl_padding: crate::__cordl::Padding<136, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+BurstString+tFloatUnion32")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstString/tFloatUnion32", feature = "Unity+Burst+BurstString+tFloatUnion32")]
    struct BurstString_tFloatUnion32, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<4, u32>,
        }
        accessors {
            safe fn m_floatingPoint, set_m_floatingPoint: f32 = 0x0;
            safe fn m_integer, set_m_integer: u32 = 0x0;
        }
        methods {
            inst fn GetExponent() -> u32;
            inst fn GetMantissa() -> u32;
            inst fn IsNegative() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+BurstString+tFloatUnion64")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstString/tFloatUnion64", feature = "Unity+Burst+BurstString+tFloatUnion64")]
    struct BurstString_tFloatUnion64, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<8, u64>,
        }
        accessors {
            safe fn m_floatingPoint, set_m_floatingPoint: f64 = 0x0;
            safe fn m_integer, set_m_integer: u64 = 0x0;
        }
        methods {
            inst fn GetExponent() -> u32;
            inst fn GetMantissa() -> u64;
            inst fn IsNegative() -> bool;
        }
    }
}
