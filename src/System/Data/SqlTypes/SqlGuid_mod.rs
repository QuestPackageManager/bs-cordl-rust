use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+SqlTypes+SqlGuid")]
cordl_type! {
    #[il2cpp("System.Data.SqlTypes", "SqlGuid", feature = "System+Data+SqlTypes+SqlGuid")]
    struct SqlGuid {
        implements {
            crate::System::Data::SqlTypes::INullable,
            crate::System::IComparable,
            crate::System::Xml::Serialization::IXmlSerializable,
        }
        fields {
            pub m_value: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            static fn Compare(x: crate::System::Data::SqlTypes::SqlGuid, y: crate::System::Data::SqlTypes::SqlGuid) -> crate::System::Data::SqlTypes::EComparison;
            inst fn CompareTo_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> i32 = "CompareTo";
            inst fn CompareTo_SqlGuid1(value: crate::System::Data::SqlTypes::SqlGuid) -> i32 = "CompareTo";
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetXsdType(schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>) -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn System_Xml_Serialization_IXmlSerializable_GetSchema() -> __il::Gc<crate::System::Xml::Schema::XmlSchema> = "System.Xml.Serialization.IXmlSerializable.GetSchema";
            inst fn System_Xml_Serialization_IXmlSerializable_ReadXml(reader: __il::Gc<crate::System::Xml::XmlReader>) = "System.Xml.Serialization.IXmlSerializable.ReadXml";
            inst fn System_Xml_Serialization_IXmlSerializable_WriteXml(writer: __il::Gc<crate::System::Xml::XmlWriter>) = "System.Xml.Serialization.IXmlSerializable.WriteXml";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Guid1(g: crate::System::Guid) = ".ctor";
            inst fn _ctor__cordl_bool0(fNull: bool) = ".ctor";
            inst fn get_IsNull() -> bool;
            inst fn get_Value() -> crate::System::Guid;
            static fn op_Equality(x: crate::System::Data::SqlTypes::SqlGuid, y: crate::System::Data::SqlTypes::SqlGuid) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn op_GreaterThan(x: crate::System::Data::SqlTypes::SqlGuid, y: crate::System::Data::SqlTypes::SqlGuid) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn op_Implicit(x: crate::System::Guid) -> crate::System::Data::SqlTypes::SqlGuid;
            static fn op_LessThan(x: crate::System::Data::SqlTypes::SqlGuid, y: crate::System::Data::SqlTypes::SqlGuid) -> crate::System::Data::SqlTypes::SqlBoolean;
        }
    }
}
