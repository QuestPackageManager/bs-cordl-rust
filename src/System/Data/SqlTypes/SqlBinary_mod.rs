use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+SqlTypes+SqlBinary")]
cordl_type! {
    #[il2cpp("System.Data.SqlTypes", "SqlBinary", feature = "System+Data+SqlTypes+SqlBinary")]
    struct SqlBinary {
        implements {
            crate::System::Data::SqlTypes::INullable,
            crate::System::IComparable,
            crate::System::Xml::Serialization::IXmlSerializable,
        }
        fields {
            pub _value: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn CompareTo_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> i32 = "CompareTo";
            inst fn CompareTo_SqlBinary1(value: crate::System::Data::SqlTypes::SqlBinary) -> i32 = "CompareTo";
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetXsdType(schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>) -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            static fn HashByteArray(rgbValue: __il::Gc<__il::Il2CppArray<u8>>, length: i32) -> i32;
            static fn PerformCompareByte(x: __il::Gc<__il::Il2CppArray<u8>>, y: __il::Gc<__il::Il2CppArray<u8>>) -> crate::System::Data::SqlTypes::EComparison;
            inst fn System_Xml_Serialization_IXmlSerializable_GetSchema() -> __il::Gc<crate::System::Xml::Schema::XmlSchema> = "System.Xml.Serialization.IXmlSerializable.GetSchema";
            inst fn System_Xml_Serialization_IXmlSerializable_ReadXml(reader: __il::Gc<crate::System::Xml::XmlReader>) = "System.Xml.Serialization.IXmlSerializable.ReadXml";
            inst fn System_Xml_Serialization_IXmlSerializable_WriteXml(writer: __il::Gc<crate::System::Xml::XmlWriter>) = "System.Xml.Serialization.IXmlSerializable.WriteXml";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Il2CppArray1(value: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor__cordl_bool0(fNull: bool) = ".ctor";
            inst fn get_IsNull() -> bool;
            inst fn get_Value() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn op_Equality(x: crate::System::Data::SqlTypes::SqlBinary, y: crate::System::Data::SqlTypes::SqlBinary) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn op_GreaterThan(x: crate::System::Data::SqlTypes::SqlBinary, y: crate::System::Data::SqlTypes::SqlBinary) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn op_Implicit(x: __il::Gc<__il::Il2CppArray<u8>>) -> crate::System::Data::SqlTypes::SqlBinary;
            static fn op_LessThan(x: crate::System::Data::SqlTypes::SqlBinary, y: crate::System::Data::SqlTypes::SqlBinary) -> crate::System::Data::SqlTypes::SqlBoolean;
        }
    }
}
