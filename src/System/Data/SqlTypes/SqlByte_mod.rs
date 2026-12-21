use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+SqlTypes+SqlByte")]
cordl_type! {
    #[il2cpp("System.Data.SqlTypes", "SqlByte", feature = "System+Data+SqlTypes+SqlByte")]
    struct SqlByte {
        implements {
            crate::System::Data::SqlTypes::INullable,
            crate::System::IComparable,
            crate::System::Xml::Serialization::IXmlSerializable,
        }
        fields {
            pub m_fNotNull: bool,
            pub m_value: u8,
        }
        methods {
            inst fn CompareTo_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> i32 = "CompareTo";
            inst fn CompareTo_SqlByte1(value: crate::System::Data::SqlTypes::SqlByte) -> i32 = "CompareTo";
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetXsdType(schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>) -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            static fn GreaterThan(x: crate::System::Data::SqlTypes::SqlByte, y: crate::System::Data::SqlTypes::SqlByte) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn LessThan(x: crate::System::Data::SqlTypes::SqlByte, y: crate::System::Data::SqlTypes::SqlByte) -> crate::System::Data::SqlTypes::SqlBoolean;
            inst fn System_Xml_Serialization_IXmlSerializable_GetSchema() -> __il::Gc<crate::System::Xml::Schema::XmlSchema> = "System.Xml.Serialization.IXmlSerializable.GetSchema";
            inst fn System_Xml_Serialization_IXmlSerializable_ReadXml(reader: __il::Gc<crate::System::Xml::XmlReader>) = "System.Xml.Serialization.IXmlSerializable.ReadXml";
            inst fn System_Xml_Serialization_IXmlSerializable_WriteXml(writer: __il::Gc<crate::System::Xml::XmlWriter>) = "System.Xml.Serialization.IXmlSerializable.WriteXml";
            inst fn ToSqlDouble() -> crate::System::Data::SqlTypes::SqlDouble;
            inst fn ToSqlInt64() -> crate::System::Data::SqlTypes::SqlInt64;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor__cordl_bool0(fNull: bool) = ".ctor";
            inst fn _ctor_u8_1(value: u8) = ".ctor";
            inst fn get_IsNull() -> bool;
            inst fn get_Value() -> u8;
            static fn op_Addition(x: crate::System::Data::SqlTypes::SqlByte, y: crate::System::Data::SqlTypes::SqlByte) -> crate::System::Data::SqlTypes::SqlByte;
            static fn op_Division(x: crate::System::Data::SqlTypes::SqlByte, y: crate::System::Data::SqlTypes::SqlByte) -> crate::System::Data::SqlTypes::SqlByte;
            static fn op_Equality(x: crate::System::Data::SqlTypes::SqlByte, y: crate::System::Data::SqlTypes::SqlByte) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn op_Explicit(x: crate::System::Data::SqlTypes::SqlInt64) -> crate::System::Data::SqlTypes::SqlByte;
            static fn op_GreaterThan(x: crate::System::Data::SqlTypes::SqlByte, y: crate::System::Data::SqlTypes::SqlByte) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn op_Implicit(x: u8) -> crate::System::Data::SqlTypes::SqlByte;
            static fn op_LessThan(x: crate::System::Data::SqlTypes::SqlByte, y: crate::System::Data::SqlTypes::SqlByte) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn op_Multiply(x: crate::System::Data::SqlTypes::SqlByte, y: crate::System::Data::SqlTypes::SqlByte) -> crate::System::Data::SqlTypes::SqlByte;
            static fn op_Subtraction(x: crate::System::Data::SqlTypes::SqlByte, y: crate::System::Data::SqlTypes::SqlByte) -> crate::System::Data::SqlTypes::SqlByte;
        }
    }
}
