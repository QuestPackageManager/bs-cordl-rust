use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+Common+SqlConvert")]
cordl_type! {
    #[il2cpp("System.Data.Common", "SqlConvert", feature = "System+Data+Common+SqlConvert")]
    class SqlConvert: __il::Il2CppObject {
        methods {
            static fn ChangeType2(value: __il::Gc<__il::Il2CppObject>, stype: crate::System::Data::Common::StorageType, _cordl_type: __il::Gc<crate::System::Type>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppObject>;
            static fn ChangeTypeForDefaultValue(value: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppObject>;
            static fn ChangeTypeForXML(value: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            static fn ConvertStringToDateTimeOffset(value: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> crate::System::DateTimeOffset;
            static fn ConvertToSqlBinary(value: __il::Gc<__il::Il2CppObject>) -> crate::System::Data::SqlTypes::SqlBinary;
            static fn ConvertToSqlBoolean(value: __il::Gc<__il::Il2CppObject>) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn ConvertToSqlByte(value: __il::Gc<__il::Il2CppObject>) -> crate::System::Data::SqlTypes::SqlByte;
            static fn ConvertToSqlBytes(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Data::SqlTypes::SqlBytes>;
            static fn ConvertToSqlChars(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Data::SqlTypes::SqlChars>;
            static fn ConvertToSqlDateTime(value: __il::Gc<__il::Il2CppObject>) -> crate::System::Data::SqlTypes::SqlDateTime;
            static fn ConvertToSqlDecimal(value: __il::Gc<__il::Il2CppObject>) -> crate::System::Data::SqlTypes::SqlDecimal;
            static fn ConvertToSqlDouble(value: __il::Gc<__il::Il2CppObject>) -> crate::System::Data::SqlTypes::SqlDouble;
            static fn ConvertToSqlGuid(value: __il::Gc<__il::Il2CppObject>) -> crate::System::Data::SqlTypes::SqlGuid;
            static fn ConvertToSqlInt16(value: __il::Gc<__il::Il2CppObject>) -> crate::System::Data::SqlTypes::SqlInt16;
            static fn ConvertToSqlInt32(value: __il::Gc<__il::Il2CppObject>) -> crate::System::Data::SqlTypes::SqlInt32;
            static fn ConvertToSqlInt64(value: __il::Gc<__il::Il2CppObject>) -> crate::System::Data::SqlTypes::SqlInt64;
            static fn ConvertToSqlMoney(value: __il::Gc<__il::Il2CppObject>) -> crate::System::Data::SqlTypes::SqlMoney;
            static fn ConvertToSqlSingle(value: __il::Gc<__il::Il2CppObject>) -> crate::System::Data::SqlTypes::SqlSingle;
            static fn ConvertToSqlString(value: __il::Gc<__il::Il2CppObject>) -> crate::System::Data::SqlTypes::SqlString;
        }
    }
}
