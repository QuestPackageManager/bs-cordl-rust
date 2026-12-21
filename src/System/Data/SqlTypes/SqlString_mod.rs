use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+SqlTypes+SqlString")]
cordl_type! {
    #[il2cpp("System.Data.SqlTypes", "SqlString", feature = "System+Data+SqlTypes+SqlString")]
    struct SqlString {
        implements {
            crate::System::Data::SqlTypes::INullable,
            crate::System::IComparable,
            crate::System::Xml::Serialization::IXmlSerializable,
        }
        fields {
            pub m_value: __il::Gc<__il::Il2CppString>,
            pub m_cmpInfo: __il::Gc<crate::System::Globalization::CompareInfo>,
            pub m_lcid: i32,
            pub m_flag: crate::System::Data::SqlTypes::SqlCompareOptions,
            pub m_fNotNull: bool,
        }
        methods {
            static fn Compare(x: crate::System::Data::SqlTypes::SqlString, y: crate::System::Data::SqlTypes::SqlString, ecExpectedResult: crate::System::Data::SqlTypes::EComparison) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn CompareBinary(x: crate::System::Data::SqlTypes::SqlString, y: crate::System::Data::SqlTypes::SqlString) -> i32;
            static fn CompareBinary2(x: crate::System::Data::SqlTypes::SqlString, y: crate::System::Data::SqlTypes::SqlString) -> i32;
            static fn CompareOptionsFromSqlCompareOptions(compareOptions: crate::System::Data::SqlTypes::SqlCompareOptions) -> crate::System::Globalization::CompareOptions;
            inst fn CompareTo_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> i32 = "CompareTo";
            inst fn CompareTo_SqlString1(value: crate::System::Data::SqlTypes::SqlString) -> i32 = "CompareTo";
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn FBinarySort() -> bool;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetXsdType(schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>) -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn SetCompareInfo();
            static fn StringCompare(x: crate::System::Data::SqlTypes::SqlString, y: crate::System::Data::SqlTypes::SqlString) -> i32;
            inst fn System_Xml_Serialization_IXmlSerializable_GetSchema() -> __il::Gc<crate::System::Xml::Schema::XmlSchema> = "System.Xml.Serialization.IXmlSerializable.GetSchema";
            inst fn System_Xml_Serialization_IXmlSerializable_ReadXml(reader: __il::Gc<crate::System::Xml::XmlReader>) = "System.Xml.Serialization.IXmlSerializable.ReadXml";
            inst fn System_Xml_Serialization_IXmlSerializable_WriteXml(writer: __il::Gc<crate::System::Xml::XmlWriter>) = "System.Xml.Serialization.IXmlSerializable.WriteXml";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn ValidateSqlCompareOptions(compareOptions: crate::System::Data::SqlTypes::SqlCompareOptions);
            inst fn _ctor_Il2CppString2(data: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_i32_SqlCompareOptions1(data: __il::Gc<__il::Il2CppString>, lcid: i32, compareOptions: crate::System::Data::SqlTypes::SqlCompareOptions) = ".ctor";
            inst fn _ctor__cordl_bool0(fNull: bool) = ".ctor";
            inst fn _ctor_i32_SqlCompareOptions_Il2CppString_CompareInfo3(lcid: i32, compareOptions: crate::System::Data::SqlTypes::SqlCompareOptions, data: __il::Gc<__il::Il2CppString>, cmpInfo: __il::Gc<crate::System::Globalization::CompareInfo>) = ".ctor";
            inst fn get_IsNull() -> bool;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
            static fn op_Addition(x: crate::System::Data::SqlTypes::SqlString, y: crate::System::Data::SqlTypes::SqlString) -> crate::System::Data::SqlTypes::SqlString;
            static fn op_Equality(x: crate::System::Data::SqlTypes::SqlString, y: crate::System::Data::SqlTypes::SqlString) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn op_Implicit(x: __il::Gc<__il::Il2CppString>) -> crate::System::Data::SqlTypes::SqlString;
        }
    }
}
