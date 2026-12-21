use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Numerics+BigInteger")]
cordl_type! {
    #[il2cpp("System.Numerics", "BigInteger", feature = "System+Numerics+BigInteger")]
    struct BigInteger {
        implements {
            crate::System::IComparable,
            crate::System::IComparable_1<crate::System::Numerics::BigInteger>,
            crate::System::IEquatable_1<crate::System::Numerics::BigInteger>,
            crate::System::IFormattable,
        }
        fields {
            pub _sign: i32,
            pub _bits: __il::Gc<__il::Il2CppArray<u32>>,
        }
        types {
            #[cfg(feature = "System+Numerics+BigInteger+GetBytesMode")]
            pub GetBytesMode = crate::System::Numerics::BigInteger_GetBytesMode;
        }
        methods {
            static fn Add(leftBits: __il::Gc<__il::Il2CppArray<u32>>, leftSign: i32, rightBits: __il::Gc<__il::Il2CppArray<u32>>, rightSign: i32) -> crate::System::Numerics::BigInteger;
            inst fn CompareTo_BigInteger1(other: crate::System::Numerics::BigInteger) -> i32 = "CompareTo";
            inst fn CompareTo_Il2CppObject2(obj: __il::Gc<__il::Il2CppObject>) -> i32 = "CompareTo";
            inst fn CompareTo_i64_0(other: i64) -> i32 = "CompareTo";
            inst fn Equals_BigInteger2(other: crate::System::Numerics::BigInteger) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_i64_1(other: i64) -> bool = "Equals";
            static fn GetDiffLength(rgu1: __il::Gc<__il::Il2CppArray<u32>>, rgu2: __il::Gc<__il::Il2CppArray<u32>>, cu: i32) -> i32;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetPartsForBitManipulation(x: __il::ByRefMut<crate::System::Numerics::BigInteger>, xd: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u32>>>, xl: __il::ByRefMut<i32>) -> bool;
            static fn Parse_IFormatProvider0(value: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::IFormatProvider>) -> crate::System::Numerics::BigInteger = "Parse";
            static fn Parse_NumberStyles_IFormatProvider1(value: __il::Gc<__il::Il2CppString>, style: crate::System::Globalization::NumberStyles, provider: __il::Gc<crate::System::IFormatProvider>) -> crate::System::Numerics::BigInteger = "Parse";
            static fn Subtract(leftBits: __il::Gc<__il::Il2CppArray<u32>>, leftSign: i32, rightBits: __il::Gc<__il::Il2CppArray<u32>>, rightSign: i32) -> crate::System::Numerics::BigInteger;
            inst fn ToByteArray_0() -> __il::Gc<__il::Il2CppArray<u8>> = "ToByteArray";
            inst fn ToByteArray__cordl_bool__cordl_bool1(isUnsigned: bool, isBigEndian: bool) -> __il::Gc<__il::Il2CppArray<u8>> = "ToByteArray";
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_IFormatProvider1(provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider2(format: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn TryGetBytes(mode: crate::System::Numerics::BigInteger_GetBytesMode, destination: crate::System::Span_1<u8>, isUnsigned: bool, isBigEndian: bool, bytesWritten: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn TryWriteBytes(destination: crate::System::Span_1<u8>, bytesWritten: __il::ByRefMut<i32>, isUnsigned: bool, isBigEndian: bool) -> bool;
            inst fn TryWriteOrCountBytes(destination: crate::System::Span_1<u8>, bytesWritten: __il::ByRefMut<i32>, isUnsigned: bool, isBigEndian: bool) -> bool;
            inst fn _ctor_Decimal6(value: crate::System::Decimal) = ".ctor";
            inst fn _ctor_Il2CppArray7(value: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppArray__cordl_bool10(value: __il::Gc<__il::Il2CppArray<u32>>, negative: bool) = ".ctor";
            inst fn _ctor_ReadOnlySpan_1__cordl_bool__cordl_bool8(value: crate::System::ReadOnlySpan_1<u8>, isUnsigned: bool, isBigEndian: bool) = ".ctor";
            inst fn _ctor_f32_4(value: f32) = ".ctor";
            inst fn _ctor_f64_5(value: f64) = ".ctor";
            inst fn _ctor_i32_0(value: i32) = ".ctor";
            inst fn _ctor_i32_Il2CppArray9(n: i32, rgu: __il::Gc<__il::Il2CppArray<u32>>) = ".ctor";
            inst fn _ctor_i64_2(value: i64) = ".ctor";
            inst fn _ctor_u32_1(value: u32) = ".ctor";
            inst fn _ctor_u64_3(value: u64) = ".ctor";
            inst fn get_IsZero() -> bool;
            static fn get_MinusOne() -> crate::System::Numerics::BigInteger;
            static fn get_Zero() -> crate::System::Numerics::BigInteger;
            static fn op_Addition(left: crate::System::Numerics::BigInteger, right: crate::System::Numerics::BigInteger) -> crate::System::Numerics::BigInteger;
            static fn op_Division(dividend: crate::System::Numerics::BigInteger, divisor: crate::System::Numerics::BigInteger) -> crate::System::Numerics::BigInteger;
            static fn op_Equality(left: crate::System::Numerics::BigInteger, right: i64) -> bool;
            static fn op_Explicit_BigInteger0(value: crate::System::Numerics::BigInteger) -> u8 = "op_Explicit";
            static fn op_Explicit_BigInteger1(value: crate::System::Numerics::BigInteger) -> i8 = "op_Explicit";
            static fn op_Explicit_BigInteger10(value: crate::System::Numerics::BigInteger) -> crate::System::Decimal = "op_Explicit";
            static fn op_Explicit_BigInteger2(value: crate::System::Numerics::BigInteger) -> i16 = "op_Explicit";
            static fn op_Explicit_BigInteger3(value: crate::System::Numerics::BigInteger) -> u16 = "op_Explicit";
            static fn op_Explicit_BigInteger4(value: crate::System::Numerics::BigInteger) -> i32 = "op_Explicit";
            static fn op_Explicit_BigInteger5(value: crate::System::Numerics::BigInteger) -> u32 = "op_Explicit";
            static fn op_Explicit_BigInteger6(value: crate::System::Numerics::BigInteger) -> i64 = "op_Explicit";
            static fn op_Explicit_BigInteger7(value: crate::System::Numerics::BigInteger) -> u64 = "op_Explicit";
            static fn op_Explicit_BigInteger8(value: crate::System::Numerics::BigInteger) -> f32 = "op_Explicit";
            static fn op_Explicit_BigInteger9(value: crate::System::Numerics::BigInteger) -> f64 = "op_Explicit";
            static fn op_Implicit_i16_2(value: i16) -> crate::System::Numerics::BigInteger = "op_Implicit";
            static fn op_Implicit_i32_4(value: i32) -> crate::System::Numerics::BigInteger = "op_Implicit";
            static fn op_Implicit_i64_6(value: i64) -> crate::System::Numerics::BigInteger = "op_Implicit";
            static fn op_Implicit_i8_1(value: i8) -> crate::System::Numerics::BigInteger = "op_Implicit";
            static fn op_Implicit_u16_3(value: u16) -> crate::System::Numerics::BigInteger = "op_Implicit";
            static fn op_Implicit_u32_5(value: u32) -> crate::System::Numerics::BigInteger = "op_Implicit";
            static fn op_Implicit_u64_7(value: u64) -> crate::System::Numerics::BigInteger = "op_Implicit";
            static fn op_Implicit_u8_0(value: u8) -> crate::System::Numerics::BigInteger = "op_Implicit";
            static fn op_Inequality_BigInteger0(left: crate::System::Numerics::BigInteger, right: crate::System::Numerics::BigInteger) -> bool = "op_Inequality";
            static fn op_Inequality_i64_1(left: crate::System::Numerics::BigInteger, right: i64) -> bool = "op_Inequality";
            static fn op_LeftShift(value: crate::System::Numerics::BigInteger, shift: i32) -> crate::System::Numerics::BigInteger;
            static fn op_LessThanOrEqual_BigInteger_BigInteger0(left: crate::System::Numerics::BigInteger, right: crate::System::Numerics::BigInteger) -> bool = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_BigInteger_i64_1(left: crate::System::Numerics::BigInteger, right: i64) -> bool = "op_LessThanOrEqual";
            static fn op_LessThanOrEqual_i64_BigInteger2(left: i64, right: crate::System::Numerics::BigInteger) -> bool = "op_LessThanOrEqual";
            static fn op_LessThan_BigInteger_i64_0(left: crate::System::Numerics::BigInteger, right: i64) -> bool = "op_LessThan";
            static fn op_LessThan_i64_BigInteger1(left: i64, right: crate::System::Numerics::BigInteger) -> bool = "op_LessThan";
            static fn op_Modulus(dividend: crate::System::Numerics::BigInteger, divisor: crate::System::Numerics::BigInteger) -> crate::System::Numerics::BigInteger;
            static fn op_Multiply(left: crate::System::Numerics::BigInteger, right: crate::System::Numerics::BigInteger) -> crate::System::Numerics::BigInteger;
            static fn op_RightShift(value: crate::System::Numerics::BigInteger, shift: i32) -> crate::System::Numerics::BigInteger;
            static fn op_Subtraction(left: crate::System::Numerics::BigInteger, right: crate::System::Numerics::BigInteger) -> crate::System::Numerics::BigInteger;
            static fn op_UnaryNegation(value: crate::System::Numerics::BigInteger) -> crate::System::Numerics::BigInteger;
        }
    }
}
#[cfg(feature = "cordl_class_System+Numerics+BigInteger+GetBytesMode")]
cordl_type! {
    #[il2cpp("System.Numerics", "BigInteger/GetBytesMode")]
    enum BigInteger_GetBytesMode: i32 {
        AllocateArray = 0i32,
        Count = 1i32,
        Span = 2i32,
    }
}
