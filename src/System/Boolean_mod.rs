use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Boolean")]
cordl_type! {
    #[il2cpp("System", "Boolean", feature = "System+Boolean")]
    struct Boolean {
        implements {
            crate::System::IComparable,
            crate::System::IComparable_1<bool>,
            crate::System::IConvertible,
            crate::System::IEquatable_1<bool>,
        }
        fields {
            pub m_value: bool,
        }
        methods {
            inst fn CompareTo_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> i32 = "CompareTo";
            inst fn CompareTo__cordl_bool1(value: bool) -> i32 = "CompareTo";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals__cordl_bool1(obj: bool) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetTypeCode() -> crate::System::TypeCode;
            static fn Parse_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> bool = "Parse";
            static fn Parse_ReadOnlySpan_1_1(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> bool = "Parse";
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
            static fn TrimWhiteSpaceAndNull(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> crate::System::ReadOnlySpan_1<__il::Il2CppChar>;
            static fn TryParse_Il2CppString0(value: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<bool>) -> bool = "TryParse";
            static fn TryParse_ReadOnlySpan_1_1(value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, result: __il::ByRefMut<bool>) -> bool = "TryParse";
        }
    }
}
