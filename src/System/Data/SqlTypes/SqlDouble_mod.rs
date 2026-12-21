use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+SqlTypes+SqlDouble")]
cordl_type! {
    #[il2cpp("System.Data.SqlTypes", "SqlDouble", feature = "System+Data+SqlTypes+SqlDouble")]
    struct SqlDouble {
        implements {
            crate::System::Data::SqlTypes::INullable,
            crate::System::IComparable,
            crate::System::Xml::Serialization::IXmlSerializable,
        }
        fields {
            pub m_fNotNull: bool,
            pub m_value: f64,
        }
        methods {
            inst fn CompareTo_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> i32 = "CompareTo";
            inst fn CompareTo_SqlDouble1(value: crate::System::Data::SqlTypes::SqlDouble) -> i32 = "CompareTo";
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetXsdType(schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>) -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            static fn GreaterThan(x: crate::System::Data::SqlTypes::SqlDouble, y: crate::System::Data::SqlTypes::SqlDouble) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn LessThan(x: crate::System::Data::SqlTypes::SqlDouble, y: crate::System::Data::SqlTypes::SqlDouble) -> crate::System::Data::SqlTypes::SqlBoolean;
            inst fn System_Xml_Serialization_IXmlSerializable_GetSchema() -> __il::Gc<crate::System::Xml::Schema::XmlSchema> = "System.Xml.Serialization.IXmlSerializable.GetSchema";
            inst fn System_Xml_Serialization_IXmlSerializable_ReadXml(reader: __il::Gc<crate::System::Xml::XmlReader>) = "System.Xml.Serialization.IXmlSerializable.ReadXml";
            inst fn System_Xml_Serialization_IXmlSerializable_WriteXml(writer: __il::Gc<crate::System::Xml::XmlWriter>) = "System.Xml.Serialization.IXmlSerializable.WriteXml";
            inst fn ToSqlSingle() -> crate::System::Data::SqlTypes::SqlSingle;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor__cordl_bool0(fNull: bool) = ".ctor";
            inst fn _ctor_f64_1(value: f64) = ".ctor";
            inst fn get_IsNull() -> bool;
            inst fn get_Value() -> f64;
            static fn op_Addition(x: crate::System::Data::SqlTypes::SqlDouble, y: crate::System::Data::SqlTypes::SqlDouble) -> crate::System::Data::SqlTypes::SqlDouble;
            static fn op_Division(x: crate::System::Data::SqlTypes::SqlDouble, y: crate::System::Data::SqlTypes::SqlDouble) -> crate::System::Data::SqlTypes::SqlDouble;
            static fn op_Equality(x: crate::System::Data::SqlTypes::SqlDouble, y: crate::System::Data::SqlTypes::SqlDouble) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn op_GreaterThan(x: crate::System::Data::SqlTypes::SqlDouble, y: crate::System::Data::SqlTypes::SqlDouble) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn op_Implicit_SqlByte1(x: crate::System::Data::SqlTypes::SqlByte) -> crate::System::Data::SqlTypes::SqlDouble = "op_Implicit";
            static fn op_Implicit_SqlDecimal7(x: crate::System::Data::SqlTypes::SqlDecimal) -> crate::System::Data::SqlTypes::SqlDouble = "op_Implicit";
            static fn op_Implicit_SqlInt16_2(x: crate::System::Data::SqlTypes::SqlInt16) -> crate::System::Data::SqlTypes::SqlDouble = "op_Implicit";
            static fn op_Implicit_SqlInt32_3(x: crate::System::Data::SqlTypes::SqlInt32) -> crate::System::Data::SqlTypes::SqlDouble = "op_Implicit";
            static fn op_Implicit_SqlInt64_4(x: crate::System::Data::SqlTypes::SqlInt64) -> crate::System::Data::SqlTypes::SqlDouble = "op_Implicit";
            static fn op_Implicit_SqlMoney6(x: crate::System::Data::SqlTypes::SqlMoney) -> crate::System::Data::SqlTypes::SqlDouble = "op_Implicit";
            static fn op_Implicit_SqlSingle5(x: crate::System::Data::SqlTypes::SqlSingle) -> crate::System::Data::SqlTypes::SqlDouble = "op_Implicit";
            static fn op_Implicit_f64_0(x: f64) -> crate::System::Data::SqlTypes::SqlDouble = "op_Implicit";
            static fn op_LessThan(x: crate::System::Data::SqlTypes::SqlDouble, y: crate::System::Data::SqlTypes::SqlDouble) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn op_Multiply(x: crate::System::Data::SqlTypes::SqlDouble, y: crate::System::Data::SqlTypes::SqlDouble) -> crate::System::Data::SqlTypes::SqlDouble;
            static fn op_Subtraction(x: crate::System::Data::SqlTypes::SqlDouble, y: crate::System::Data::SqlTypes::SqlDouble) -> crate::System::Data::SqlTypes::SqlDouble;
            static fn op_UnaryNegation(x: crate::System::Data::SqlTypes::SqlDouble) -> crate::System::Data::SqlTypes::SqlDouble;
        }
    }
}
