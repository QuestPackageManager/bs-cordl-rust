use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Decimal")]
cordl_type! {
    #[il2cpp("System", "Decimal", feature = "System+Decimal")]
    struct Decimal, default = zeroed {
        implements {
            crate::System::IComparable,
            crate::System::IComparable_1<crate::System::Decimal>,
            crate::System::IConvertible,
            crate::System::IEquatable_1<crate::System::Decimal>,
            crate::System::IFormattable,
            crate::System::ISpanFormattable,
            crate::System::Runtime::Serialization::IDeserializationCallback,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<16, u64>,
        }
        accessors {
            safe fn flags, set_flags: i32 = 0x0;
            safe fn hi, set_hi: i32 = 0x4;
            safe fn lo, set_lo: i32 = 0x8;
            safe fn mid, set_mid: i32 = 0xc;
            safe fn ulomidLE, set_ulomidLE: u64 = 0x8;
        }
        types {
            #[cfg(feature = "System+Decimal+DecCalc")]
            pub DecCalc = crate::System::Decimal_DecCalc;
        }
        methods {
            static fn Abs(d: __il::ByRefMut<crate::System::Decimal>) -> crate::System::Decimal;
            static fn Add(d1: crate::System::Decimal, d2: crate::System::Decimal) -> crate::System::Decimal;
            static fn AsMutable(d: __il::ByRefMut<crate::System::Decimal>) -> crate::System::Decimal_DecCalc as __il::ByRefMut<crate::System::Decimal_DecCalc>;
            static fn Compare(d1: crate::System::Decimal, d2: crate::System::Decimal) -> i32;
            inst fn CompareTo_Decimal1(value: crate::System::Decimal) -> i32 = "CompareTo";
            inst fn CompareTo_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> i32 = "CompareTo";
            static fn DecDivMod1E9(value: __il::ByRefMut<crate::System::Decimal>) -> u32;
            static fn Divide(d1: crate::System::Decimal, d2: crate::System::Decimal) -> crate::System::Decimal;
            inst fn Equals_Decimal1(value: crate::System::Decimal) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            static fn GetBits(d: crate::System::Decimal) -> __il::Gc<__il::Il2CppArray<i32>>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetTypeCode() -> crate::System::TypeCode;
            static fn IsValid(flags: i32) -> bool;
            static fn Max(d1: __il::ByRefMut<crate::System::Decimal>, d2: __il::ByRefMut<crate::System::Decimal>) -> crate::System::Decimal as __il::ByRefMut<crate::System::Decimal>;
            static fn Min(d1: __il::ByRefMut<crate::System::Decimal>, d2: __il::ByRefMut<crate::System::Decimal>) -> crate::System::Decimal as __il::ByRefMut<crate::System::Decimal>;
            static fn Multiply(d1: crate::System::Decimal, d2: crate::System::Decimal) -> crate::System::Decimal;
            static fn Negate(d: crate::System::Decimal) -> crate::System::Decimal;
            static fn Parse_IFormatProvider0(s: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::IFormatProvider>) -> crate::System::Decimal = "Parse";
            static fn Parse_NumberStyles_IFormatProvider1(s: __il::Gc<__il::Il2CppString>, style: crate::System::Globalization::NumberStyles, provider: __il::Gc<crate::System::IFormatProvider>) -> crate::System::Decimal = "Parse";
            static fn Round_ByRefMut_MidpointRounding1(d: __il::ByRefMut<crate::System::Decimal>, decimals: i32, mode: crate::System::MidpointRounding) -> crate::System::Decimal = "Round";
            static fn Round_Decimal0(d: crate::System::Decimal, decimals: i32) -> crate::System::Decimal = "Round";
            inst fn System_IConvertible_ToBoolean(provider: __il::Gc<crate::System::IFormatProvider>) -> bool = "System.IConvertible.ToBoolean";
            inst fn System_IConvertible_ToByte(provider: __il::Gc<crate::System::IFormatProvider>) -> u8 = "System.IConvertible.ToByte";
            inst fn System_IConvertible_ToChar(provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Il2CppChar = "System.IConvertible.ToChar";
            inst fn System_IConvertible_ToDateTime(provider: __il::Gc<crate::System::IFormatProvider>) -> crate::System::DateTime = "System.IConvertible.ToDateTime";
            inst fn System_IConvertible_ToDecimal(provider: __il::Gc<crate::System::IFormatProvider>) -> crate::System::Decimal = "System.IConvertible.ToDecimal";
            inst fn System_IConvertible_ToDouble(provider: __il::Gc<crate::System::IFormatProvider>) -> f64 = "System.IConvertible.ToDouble";
            inst fn System_IConvertible_ToInt16(provider: __il::Gc<crate::System::IFormatProvider>) -> i16 = "System.IConvertible.ToInt16";
            inst fn System_IConvertible_ToInt32(provider: __il::Gc<crate::System::IFormatProvider>) -> i32 = "System.IConvertible.ToInt32";
            inst fn System_IConvertible_ToInt64(provider: __il::Gc<crate::System::IFormatProvider>) -> i64 = "System.IConvertible.ToInt64";
            inst fn System_IConvertible_ToSByte(provider: __il::Gc<crate::System::IFormatProvider>) -> i8 = "System.IConvertible.ToSByte";
            inst fn System_IConvertible_ToSingle(provider: __il::Gc<crate::System::IFormatProvider>) -> f32 = "System.IConvertible.ToSingle";
            inst fn System_IConvertible_ToType(_cordl_type: __il::Gc<crate::System::Type>, provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppObject> = "System.IConvertible.ToType";
            inst fn System_IConvertible_ToUInt16(provider: __il::Gc<crate::System::IFormatProvider>) -> u16 = "System.IConvertible.ToUInt16";
            inst fn System_IConvertible_ToUInt32(provider: __il::Gc<crate::System::IFormatProvider>) -> u32 = "System.IConvertible.ToUInt32";
            inst fn System_IConvertible_ToUInt64(provider: __il::Gc<crate::System::IFormatProvider>) -> u64 = "System.IConvertible.ToUInt64";
            inst fn System_Runtime_Serialization_IDeserializationCallback_OnDeserialization(sender: __il::Gc<__il::Il2CppObject>) = "System.Runtime.Serialization.IDeserializationCallback.OnDeserialization";
            static fn ToByte(value: crate::System::Decimal) -> u8;
            static fn ToDouble(d: crate::System::Decimal) -> f64;
            static fn ToInt16(value: crate::System::Decimal) -> i16;
            static fn ToInt32(d: crate::System::Decimal) -> i32;
            static fn ToInt64(d: crate::System::Decimal) -> i64;
            static fn ToSByte(value: crate::System::Decimal) -> i8;
            static fn ToSingle(d: crate::System::Decimal) -> f32;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_IFormatProvider1(provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider2(format: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToUInt16(value: crate::System::Decimal) -> u16;
            static fn ToUInt32(d: crate::System::Decimal) -> u32;
            static fn ToUInt64(d: crate::System::Decimal) -> u64;
            static fn Truncate_ByRefMut1(d: __il::ByRefMut<crate::System::Decimal>) = "Truncate";
            static fn Truncate_Decimal0(d: crate::System::Decimal) -> crate::System::Decimal = "Truncate";
            inst fn TryFormat(destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, provider: __il::Gc<crate::System::IFormatProvider>) -> bool;
            static fn TryParse(s: __il::Gc<__il::Il2CppString>, style: crate::System::Globalization::NumberStyles, provider: __il::Gc<crate::System::IFormatProvider>, result: __il::ByRefMut<crate::System::Decimal>) -> bool;
            inst fn _ctor_ByRef_i32_8(d: __il::ByRef<crate::System::Decimal>, flags: i32) = ".ctor";
            inst fn _ctor_Il2CppArray6(bits: __il::Gc<__il::Il2CppArray<i32>>) = ".ctor";
            inst fn _ctor_f32_4(value: f32) = ".ctor";
            inst fn _ctor_f64_5(value: f64) = ".ctor";
            inst fn _ctor_i32_0(value: i32) = ".ctor";
            inst fn _ctor_i32_i32_i32__cordl_bool_u8_7(lo: i32, mid: i32, hi: i32, isNegative: bool, scale: u8) = ".ctor";
            inst fn _ctor_i64_2(value: i64) = ".ctor";
            inst fn _ctor_u32_1(value: u32) = ".ctor";
            inst fn _ctor_u64_3(value: u64) = ".ctor";
            inst fn get_High() -> u32;
            inst fn get_IsNegative() -> bool;
            inst fn get_Low() -> u32;
            inst fn get_Low64() -> u64;
            inst fn get_Mid() -> u32;
            inst fn get_Scale() -> i32;
            static fn op_Addition(d1: crate::System::Decimal, d2: crate::System::Decimal) -> crate::System::Decimal;
            static fn op_Division(d1: crate::System::Decimal, d2: crate::System::Decimal) -> crate::System::Decimal;
            static fn op_Equality(d1: crate::System::Decimal, d2: crate::System::Decimal) -> bool;
            static fn op_Explicit_Decimal2(value: crate::System::Decimal) -> i32 = "op_Explicit";
            static fn op_Explicit_Decimal3(value: crate::System::Decimal) -> i64 = "op_Explicit";
            static fn op_Explicit_Decimal4(value: crate::System::Decimal) -> u64 = "op_Explicit";
            static fn op_Explicit_Decimal5(value: crate::System::Decimal) -> f32 = "op_Explicit";
            static fn op_Explicit_Decimal6(value: crate::System::Decimal) -> f64 = "op_Explicit";
            static fn op_Explicit_f32_0(value: f32) -> crate::System::Decimal = "op_Explicit";
            static fn op_Explicit_f64_1(value: f64) -> crate::System::Decimal = "op_Explicit";
            static fn op_GreaterThan(d1: crate::System::Decimal, d2: crate::System::Decimal) -> bool;
            static fn op_GreaterThanOrEqual(d1: crate::System::Decimal, d2: crate::System::Decimal) -> bool;
            static fn op_Implicit_Il2CppChar4(value: __il::Il2CppChar) -> crate::System::Decimal = "op_Implicit";
            static fn op_Implicit_i16_2(value: i16) -> crate::System::Decimal = "op_Implicit";
            static fn op_Implicit_i32_5(value: i32) -> crate::System::Decimal = "op_Implicit";
            static fn op_Implicit_i64_7(value: i64) -> crate::System::Decimal = "op_Implicit";
            static fn op_Implicit_i8_1(value: i8) -> crate::System::Decimal = "op_Implicit";
            static fn op_Implicit_u16_3(value: u16) -> crate::System::Decimal = "op_Implicit";
            static fn op_Implicit_u32_6(value: u32) -> crate::System::Decimal = "op_Implicit";
            static fn op_Implicit_u64_8(value: u64) -> crate::System::Decimal = "op_Implicit";
            static fn op_Implicit_u8_0(value: u8) -> crate::System::Decimal = "op_Implicit";
            static fn op_Increment(d: crate::System::Decimal) -> crate::System::Decimal;
            static fn op_Inequality(d1: crate::System::Decimal, d2: crate::System::Decimal) -> bool;
            static fn op_LessThan(d1: crate::System::Decimal, d2: crate::System::Decimal) -> bool;
            static fn op_LessThanOrEqual(d1: crate::System::Decimal, d2: crate::System::Decimal) -> bool;
            static fn op_Multiply(d1: crate::System::Decimal, d2: crate::System::Decimal) -> crate::System::Decimal;
            static fn op_Subtraction(d1: crate::System::Decimal, d2: crate::System::Decimal) -> crate::System::Decimal;
            static fn op_UnaryNegation(d: crate::System::Decimal) -> crate::System::Decimal;
        }
    }
}
#[cfg(feature = "cordl_class_System+Decimal+DecCalc")]
cordl_type! {
    #[il2cpp("System", "Decimal/DecCalc", feature = "System+Decimal+DecCalc")]
    struct Decimal_DecCalc, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<16, u64>,
        }
        accessors {
            safe fn uflags, set_uflags: u32 = 0x0;
            safe fn uhi, set_uhi: u32 = 0x4;
            safe fn ulo, set_ulo: u32 = 0x8;
            safe fn umid, set_umid: u32 = 0xc;
            safe fn ulomidLE, set_ulomidLE: u64 = 0x8;
        }
        types {
            #[cfg(feature = "System+Decimal+DecCalc+Buf12")]
            pub Buf12 = crate::System::Decimal_DecCalc_Buf12;
            #[cfg(feature = "System+Decimal+DecCalc+Buf16")]
            pub Buf16 = crate::System::Decimal_DecCalc_Buf16;
            #[cfg(feature = "System+Decimal+DecCalc+Buf24")]
            pub Buf24 = crate::System::Decimal_DecCalc_Buf24;
            #[cfg(feature = "System+Decimal+DecCalc+PowerOvfl")]
            pub PowerOvfl = crate::System::Decimal_DecCalc_PowerOvfl;
            #[cfg(feature = "System+Decimal+DecCalc+RoundingMode")]
            pub RoundingMode = crate::System::Decimal_DecCalc_RoundingMode;
        }
        methods {
            static fn Add32To96(bufNum: __il::ByRefMut<crate::System::Decimal_DecCalc_Buf12>, value: u32) -> bool;
            static fn DecAddSub(d1: __il::ByRefMut<crate::System::Decimal_DecCalc>, d2: __il::ByRefMut<crate::System::Decimal_DecCalc>, sign: bool);
            static fn DecDivMod1E9(value: __il::ByRefMut<crate::System::Decimal_DecCalc>) -> u32;
            static fn Div128By96(bufNum: __il::ByRefMut<crate::System::Decimal_DecCalc_Buf16>, bufDen: __il::ByRefMut<crate::System::Decimal_DecCalc_Buf12>) -> u32;
            static fn Div96By32(bufNum: __il::ByRefMut<crate::System::Decimal_DecCalc_Buf12>, den: u32) -> u32;
            static fn Div96By64(bufNum: __il::ByRefMut<crate::System::Decimal_DecCalc_Buf12>, den: u64) -> u32;
            static fn Div96ByConst(high64: __il::ByRefMut<u64>, low: __il::ByRefMut<u32>, pow: u32) -> bool;
            static fn DivByConst(result: __il::Gc<__il::Il2CppObject>, hiRes: u32, quotient: __il::ByRefMut<u32>, remainder: __il::ByRefMut<u32>, power: u32) -> u32;
            static fn GetExponent_f32_0(f: f32) -> u32 = "GetExponent";
            static fn GetExponent_f64_1(d: f64) -> u32 = "GetExponent";
            static fn GetHashCode(d: __il::ByRef<crate::System::Decimal>) -> i32;
            static fn IncreaseScale(bufNum: __il::ByRefMut<crate::System::Decimal_DecCalc_Buf12>, power: u32) -> u32;
            static fn IncreaseScale64(bufNum: __il::ByRefMut<crate::System::Decimal_DecCalc_Buf12>, power: u32);
            static fn InternalRound(d: __il::ByRefMut<crate::System::Decimal_DecCalc>, scale: u32, mode: crate::System::Decimal_DecCalc_RoundingMode);
            static fn LeadingZeroCount(value: u32) -> i32;
            static fn OverflowUnscale(bufQuo: __il::ByRefMut<crate::System::Decimal_DecCalc_Buf12>, scale: i32, sticky: bool) -> i32;
            static fn ScaleResult(bufRes: __il::Gc<__il::Il2CppObject>, hiRes: u32, scale: i32) -> i32;
            static fn SearchScale(bufQuo: __il::ByRefMut<crate::System::Decimal_DecCalc_Buf12>, scale: i32) -> i32;
            static fn UInt32x32To64(a: u32, b: u32) -> u64;
            static fn UInt64x64To128(a: u64, b: u64, result: __il::ByRefMut<crate::System::Decimal_DecCalc>);
            static fn Unscale(low: __il::ByRefMut<u32>, high64: __il::ByRefMut<u64>, scale: __il::ByRefMut<i32>);
            static fn VarDecCmp(d1: __il::ByRef<crate::System::Decimal>, d2: __il::ByRef<crate::System::Decimal>) -> i32;
            static fn VarDecCmpSub(d1: __il::ByRef<crate::System::Decimal>, d2: __il::ByRef<crate::System::Decimal>) -> i32;
            static fn VarDecDiv(d1: __il::ByRefMut<crate::System::Decimal_DecCalc>, d2: __il::ByRefMut<crate::System::Decimal_DecCalc>);
            static fn VarDecFromR4(input: f32, result: __il::ByRefMut<crate::System::Decimal_DecCalc>);
            static fn VarDecFromR8(input: f64, result: __il::ByRefMut<crate::System::Decimal_DecCalc>);
            static fn VarDecMul(d1: __il::ByRefMut<crate::System::Decimal_DecCalc>, d2: __il::ByRefMut<crate::System::Decimal_DecCalc>);
            static fn VarR4FromDec(value: __il::ByRef<crate::System::Decimal>) -> f32;
            static fn VarR8FromDec(value: __il::ByRef<crate::System::Decimal>) -> f64;
            inst fn get_High() -> u32;
            inst fn get_IsNegative() -> bool;
            inst fn get_Low() -> u32;
            inst fn get_Low64() -> u64;
            inst fn get_Mid() -> u32;
            inst fn set_High(value: u32);
            inst fn set_Low(value: u32);
            inst fn set_Low64(value: u64);
            inst fn set_Mid(value: u32);
        }
    }
}
#[cfg(feature = "cordl_class_System+Decimal+DecCalc+Buf12")]
cordl_type! {
    #[il2cpp("System", "Decimal/DecCalc/Buf12", feature = "System+Decimal+DecCalc+Buf12")]
    struct Decimal_DecCalc_Buf12, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<16, u64>,
        }
        accessors {
            safe fn U0, set_U0: u32 = 0x0;
            safe fn U1, set_U1: u32 = 0x4;
            safe fn U2, set_U2: u32 = 0x8;
            safe fn ulo64LE, set_ulo64LE: u64 = 0x0;
            safe fn uhigh64LE, set_uhigh64LE: u64 = 0x8;
        }
        methods {
            inst fn get_High64() -> u64;
            inst fn get_Low64() -> u64;
            inst fn set_High64(value: u64);
            inst fn set_Low64(value: u64);
        }
    }
}
#[cfg(feature = "cordl_class_System+Decimal+DecCalc+Buf16")]
cordl_type! {
    #[il2cpp("System", "Decimal/DecCalc/Buf16", feature = "System+Decimal+DecCalc+Buf16")]
    struct Decimal_DecCalc_Buf16, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<16, u64>,
        }
        accessors {
            safe fn U0, set_U0: u32 = 0x0;
            safe fn U1, set_U1: u32 = 0x4;
            safe fn U2, set_U2: u32 = 0x8;
            safe fn U3, set_U3: u32 = 0xc;
            safe fn ulo64LE, set_ulo64LE: u64 = 0x0;
            safe fn uhigh64LE, set_uhigh64LE: u64 = 0x8;
        }
        methods {
            inst fn get_High64() -> u64;
            inst fn get_Low64() -> u64;
            inst fn set_High64(value: u64);
            inst fn set_Low64(value: u64);
        }
    }
}
#[cfg(feature = "cordl_class_System+Decimal+DecCalc+Buf24")]
cordl_type! {
    #[il2cpp("System", "Decimal/DecCalc/Buf24", feature = "System+Decimal+DecCalc+Buf24")]
    struct Decimal_DecCalc_Buf24, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<24, u64>,
        }
        accessors {
            safe fn U0, set_U0: u32 = 0x0;
            safe fn U1, set_U1: u32 = 0x4;
            safe fn U2, set_U2: u32 = 0x8;
            safe fn U3, set_U3: u32 = 0xc;
            safe fn U4, set_U4: u32 = 0x10;
            safe fn U5, set_U5: u32 = 0x14;
            safe fn ulo64LE, set_ulo64LE: u64 = 0x0;
            safe fn umid64LE, set_umid64LE: u64 = 0x8;
            safe fn uhigh64LE, set_uhigh64LE: u64 = 0x10;
        }
        methods {
            inst fn get_Low64() -> u64;
            inst fn set_High64(value: u64);
            inst fn set_Low64(value: u64);
            inst fn set_Mid64(value: u64);
        }
    }
}
#[cfg(feature = "cordl_class_System+Decimal+DecCalc+PowerOvfl")]
cordl_type! {
    #[il2cpp("System", "Decimal/DecCalc/PowerOvfl", feature = "System+Decimal+DecCalc+PowerOvfl")]
    struct Decimal_DecCalc_PowerOvfl {
        fields {
            pub Hi: u32,
            pub MidLo: u64,
        }
        methods {
            inst fn _ctor(hi: u32, mid: u32, lo: u32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Decimal+DecCalc+RoundingMode")]
cordl_type! {
    #[il2cpp("System", "Decimal/DecCalc/RoundingMode")]
    enum Decimal_DecCalc_RoundingMode: i32 {
        ToEven = 0i32,
        AwayFromZero = 1i32,
        Truncate = 2i32,
        Floor = 3i32,
        Ceiling = 4i32,
    }
}
