use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+SqlTypes+SqlMoney")]
cordl_type! {
    #[il2cpp("System.Data.SqlTypes", "SqlMoney", feature = "System+Data+SqlTypes+SqlMoney")]
    struct SqlMoney {
        implements {
            crate::System::Data::SqlTypes::INullable,
            crate::System::IComparable,
            crate::System::Xml::Serialization::IXmlSerializable,
        }
        fields {
            pub _fNotNull: bool,
            pub _value: i64,
        }
        methods {
            inst fn CompareTo_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> i32 = "CompareTo";
            inst fn CompareTo_SqlMoney1(value: crate::System::Data::SqlTypes::SqlMoney) -> i32 = "CompareTo";
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetXsdType(schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>) -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            static fn GreaterThan(x: crate::System::Data::SqlTypes::SqlMoney, y: crate::System::Data::SqlTypes::SqlMoney) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn LessThan(x: crate::System::Data::SqlTypes::SqlMoney, y: crate::System::Data::SqlTypes::SqlMoney) -> crate::System::Data::SqlTypes::SqlBoolean;
            inst fn System_Xml_Serialization_IXmlSerializable_GetSchema() -> __il::Gc<crate::System::Xml::Schema::XmlSchema> = "System.Xml.Serialization.IXmlSerializable.GetSchema";
            inst fn System_Xml_Serialization_IXmlSerializable_ReadXml(reader: __il::Gc<crate::System::Xml::XmlReader>) = "System.Xml.Serialization.IXmlSerializable.ReadXml";
            inst fn System_Xml_Serialization_IXmlSerializable_WriteXml(writer: __il::Gc<crate::System::Xml::XmlWriter>) = "System.Xml.Serialization.IXmlSerializable.WriteXml";
            inst fn ToDecimal() -> crate::System::Decimal;
            inst fn ToDouble() -> f64;
            inst fn ToSqlDecimal() -> crate::System::Data::SqlTypes::SqlDecimal;
            inst fn ToSqlDouble() -> crate::System::Data::SqlTypes::SqlDouble;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Decimal4(value: crate::System::Decimal) = ".ctor";
            inst fn _ctor__cordl_bool0(fNull: bool) = ".ctor";
            inst fn _ctor_i32_2(value: i32) = ".ctor";
            inst fn _ctor_i64_3(value: i64) = ".ctor";
            inst fn _ctor_i64_i32_1(value: i64, ignored: i32) = ".ctor";
            inst fn get_IsNull() -> bool;
            inst fn get_Value() -> crate::System::Decimal;
            static fn op_Addition(x: crate::System::Data::SqlTypes::SqlMoney, y: crate::System::Data::SqlTypes::SqlMoney) -> crate::System::Data::SqlTypes::SqlMoney;
            static fn op_Division(x: crate::System::Data::SqlTypes::SqlMoney, y: crate::System::Data::SqlTypes::SqlMoney) -> crate::System::Data::SqlTypes::SqlMoney;
            static fn op_Equality(x: crate::System::Data::SqlTypes::SqlMoney, y: crate::System::Data::SqlTypes::SqlMoney) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn op_Explicit(x: crate::System::Data::SqlTypes::SqlDecimal) -> crate::System::Data::SqlTypes::SqlMoney;
            static fn op_GreaterThan(x: crate::System::Data::SqlTypes::SqlMoney, y: crate::System::Data::SqlTypes::SqlMoney) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn op_Implicit_Decimal0(x: crate::System::Decimal) -> crate::System::Data::SqlTypes::SqlMoney = "op_Implicit";
            static fn op_Implicit_SqlByte2(x: crate::System::Data::SqlTypes::SqlByte) -> crate::System::Data::SqlTypes::SqlMoney = "op_Implicit";
            static fn op_Implicit_SqlInt16_3(x: crate::System::Data::SqlTypes::SqlInt16) -> crate::System::Data::SqlTypes::SqlMoney = "op_Implicit";
            static fn op_Implicit_SqlInt32_4(x: crate::System::Data::SqlTypes::SqlInt32) -> crate::System::Data::SqlTypes::SqlMoney = "op_Implicit";
            static fn op_Implicit_SqlInt64_5(x: crate::System::Data::SqlTypes::SqlInt64) -> crate::System::Data::SqlTypes::SqlMoney = "op_Implicit";
            static fn op_Implicit_i64_1(x: i64) -> crate::System::Data::SqlTypes::SqlMoney = "op_Implicit";
            static fn op_LessThan(x: crate::System::Data::SqlTypes::SqlMoney, y: crate::System::Data::SqlTypes::SqlMoney) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn op_Multiply(x: crate::System::Data::SqlTypes::SqlMoney, y: crate::System::Data::SqlTypes::SqlMoney) -> crate::System::Data::SqlTypes::SqlMoney;
            static fn op_Subtraction(x: crate::System::Data::SqlTypes::SqlMoney, y: crate::System::Data::SqlTypes::SqlMoney) -> crate::System::Data::SqlTypes::SqlMoney;
            static fn op_UnaryNegation(x: crate::System::Data::SqlTypes::SqlMoney) -> crate::System::Data::SqlTypes::SqlMoney;
        }
    }
}
