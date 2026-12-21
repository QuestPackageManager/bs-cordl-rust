use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+SqlTypes+SqlBoolean")]
cordl_type! {
    #[il2cpp("System.Data.SqlTypes", "SqlBoolean", feature = "System+Data+SqlTypes+SqlBoolean")]
    struct SqlBoolean {
        implements {
            crate::System::Data::SqlTypes::INullable,
            crate::System::IComparable,
            crate::System::Xml::Serialization::IXmlSerializable,
        }
        fields {
            pub m_value: u8,
        }
        methods {
            static fn And(x: crate::System::Data::SqlTypes::SqlBoolean, y: crate::System::Data::SqlTypes::SqlBoolean) -> crate::System::Data::SqlTypes::SqlBoolean;
            inst fn CompareTo_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> i32 = "CompareTo";
            inst fn CompareTo_SqlBoolean1(value: crate::System::Data::SqlTypes::SqlBoolean) -> i32 = "CompareTo";
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetXsdType(schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>) -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            static fn Or(x: crate::System::Data::SqlTypes::SqlBoolean, y: crate::System::Data::SqlTypes::SqlBoolean) -> crate::System::Data::SqlTypes::SqlBoolean;
            inst fn System_Xml_Serialization_IXmlSerializable_GetSchema() -> __il::Gc<crate::System::Xml::Schema::XmlSchema> = "System.Xml.Serialization.IXmlSerializable.GetSchema";
            inst fn System_Xml_Serialization_IXmlSerializable_ReadXml(reader: __il::Gc<crate::System::Xml::XmlReader>) = "System.Xml.Serialization.IXmlSerializable.ReadXml";
            inst fn System_Xml_Serialization_IXmlSerializable_WriteXml(writer: __il::Gc<crate::System::Xml::XmlWriter>) = "System.Xml.Serialization.IXmlSerializable.WriteXml";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor__cordl_bool0(value: bool) = ".ctor";
            inst fn _ctor_i32_1(value: i32) = ".ctor";
            inst fn _ctor_i32__cordl_bool2(value: i32, fNull: bool) = ".ctor";
            inst fn get_ByteValue() -> u8;
            inst fn get_IsFalse() -> bool;
            inst fn get_IsNull() -> bool;
            inst fn get_IsTrue() -> bool;
            inst fn get_Value() -> bool;
            static fn op_BitwiseAnd(x: crate::System::Data::SqlTypes::SqlBoolean, y: crate::System::Data::SqlTypes::SqlBoolean) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn op_BitwiseOr(x: crate::System::Data::SqlTypes::SqlBoolean, y: crate::System::Data::SqlTypes::SqlBoolean) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn op_Equality(x: crate::System::Data::SqlTypes::SqlBoolean, y: crate::System::Data::SqlTypes::SqlBoolean) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn op_Implicit(x: bool) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn op_True(x: crate::System::Data::SqlTypes::SqlBoolean) -> bool;
        }
    }
}
