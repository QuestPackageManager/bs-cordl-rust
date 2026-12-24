use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+UInt64")]
cordl_type! {
    #[il2cpp("System", "UInt64", feature = "System+UInt64")]
    struct UInt64 {
        implements {
            crate::System::IComparable,
            crate::System::IComparable_1<u64>,
            crate::System::IConvertible,
            crate::System::IEquatable_1<u64>,
            crate::System::IFormattable,
            crate::System::ISpanFormattable,
        }
        fields {
            pub m_value: u64,
        }
        methods {
            inst fn CompareTo_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> i32 = "CompareTo";
            inst fn CompareTo_u64_1(value: u64) -> i32 = "CompareTo";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_u64_1(obj: u64) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetTypeCode() -> crate::System::TypeCode;
            static fn Parse_IFormatProvider2(s: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::IFormatProvider>) -> u64 = "Parse";
            static fn Parse_Il2CppString0(s: __il::Gc<__il::Il2CppString>) -> u64 = "Parse";
            static fn Parse_NumberStyles1(s: __il::Gc<__il::Il2CppString>, style: crate::System::Globalization::NumberStyles) -> u64 = "Parse";
            static fn Parse_NumberStyles_IFormatProvider3(s: __il::Gc<__il::Il2CppString>, style: crate::System::Globalization::NumberStyles, provider: __il::Gc<crate::System::IFormatProvider>) -> u64 = "Parse";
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
            inst fn ToString_IFormatProvider1(provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString2(format: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider3(format: __il::Gc<__il::Il2CppString>, provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn TryFormat(destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, provider: __il::Gc<crate::System::IFormatProvider>) -> bool;
            static fn TryParse_ByRefMut0(s: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<u64>) -> bool = "TryParse";
            static fn TryParse_NumberStyles_IFormatProvider_ByRefMut1(s: __il::Gc<__il::Il2CppString>, style: crate::System::Globalization::NumberStyles, provider: __il::Gc<crate::System::IFormatProvider>, result: __il::ByRefMut<u64>) -> bool = "TryParse";
        }
    }
}
