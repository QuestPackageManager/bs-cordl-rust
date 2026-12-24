use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Double")]
cordl_type! {
    #[il2cpp("System", "Double", feature = "System+Double")]
    struct Double {
        implements {
            crate::System::IComparable,
            crate::System::IComparable_1<f64>,
            crate::System::IConvertible,
            crate::System::IEquatable_1<f64>,
            crate::System::IFormattable,
            crate::System::ISpanFormattable,
        }
        fields {
            pub m_value: f64,
        }
        methods {
            inst fn CompareTo_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> i32 = "CompareTo";
            inst fn CompareTo_f64_1(value: f64) -> i32 = "CompareTo";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_f64_1(obj: f64) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetTypeCode() -> crate::System::TypeCode;
            static fn IsFinite(d: f64) -> bool;
            static fn IsInfinity(d: f64) -> bool;
            static fn IsNaN(d: f64) -> bool;
            static fn IsNegative(d: f64) -> bool;
            static fn IsNegativeInfinity(d: f64) -> bool;
            static fn IsPositiveInfinity(d: f64) -> bool;
            static fn Parse_IFormatProvider1(s: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::IFormatProvider>) -> f64 = "Parse";
            static fn Parse_Il2CppString0(s: __il::Gc<__il::Il2CppString>) -> f64 = "Parse";
            static fn Parse_NumberStyles_IFormatProvider2(s: __il::Gc<__il::Il2CppString>, style: crate::System::Globalization::NumberStyles, provider: __il::Gc<crate::System::IFormatProvider>) -> f64 = "Parse";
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
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_IFormatProvider2(provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString1(format: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider3(format: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn TryFormat(destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, provider: __il::Gc<crate::System::IFormatProvider>) -> bool;
            static fn TryParse_Il2CppString_ByRefMut0(s: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<f64>) -> bool = "TryParse";
            static fn TryParse_Il2CppString_NumberStyles_IFormatProvider_ByRefMut1(s: __il::Gc<__il::Il2CppString>, style: crate::System::Globalization::NumberStyles, provider: __il::Gc<crate::System::IFormatProvider>, result: __il::ByRefMut<f64>) -> bool = "TryParse";
            static fn TryParse_ReadOnlySpan_1_NumberStyles_NumberFormatInfo_ByRefMut2(s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, style: crate::System::Globalization::NumberStyles, info: __il::Gc<crate::System::Globalization::NumberFormatInfo>, result: __il::ByRefMut<f64>) -> bool = "TryParse";
        }
    }
}
