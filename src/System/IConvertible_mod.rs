use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IConvertible")]
cordl_type! {
    #[il2cpp("System", "IConvertible", feature = "System+IConvertible")]
    interface IConvertible, contract = IConvertible_Methods {
        methods {
            virtual(0) fn GetTypeCode() -> crate::System::TypeCode;
            virtual(1) fn ToBoolean(provider: __il::Gc<crate::System::IFormatProvider>) -> bool;
            virtual(4) fn ToByte(provider: __il::Gc<crate::System::IFormatProvider>) -> u8;
            virtual(2) fn ToChar(provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Il2CppChar;
            virtual(14) fn ToDateTime(provider: __il::Gc<crate::System::IFormatProvider>) -> crate::System::DateTime;
            virtual(13) fn ToDecimal(provider: __il::Gc<crate::System::IFormatProvider>) -> crate::System::Decimal;
            virtual(12) fn ToDouble(provider: __il::Gc<crate::System::IFormatProvider>) -> f64;
            virtual(5) fn ToInt16(provider: __il::Gc<crate::System::IFormatProvider>) -> i16;
            virtual(7) fn ToInt32(provider: __il::Gc<crate::System::IFormatProvider>) -> i32;
            virtual(9) fn ToInt64(provider: __il::Gc<crate::System::IFormatProvider>) -> i64;
            virtual(3) fn ToSByte(provider: __il::Gc<crate::System::IFormatProvider>) -> i8;
            virtual(11) fn ToSingle(provider: __il::Gc<crate::System::IFormatProvider>) -> f32;
            virtual(15) fn ToString(provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString>;
            virtual(16) fn ToType(conversionType: __il::Gc<crate::System::Type>, provider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppObject>;
            virtual(6) fn ToUInt16(provider: __il::Gc<crate::System::IFormatProvider>) -> u16;
            virtual(8) fn ToUInt32(provider: __il::Gc<crate::System::IFormatProvider>) -> u32;
            virtual(10) fn ToUInt64(provider: __il::Gc<crate::System::IFormatProvider>) -> u64;
        }
    }
}
