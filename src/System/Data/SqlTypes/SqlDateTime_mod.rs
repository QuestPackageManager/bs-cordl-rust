use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+SqlTypes+SqlDateTime")]
cordl_type! {
    #[il2cpp("System.Data.SqlTypes", "SqlDateTime", feature = "System+Data+SqlTypes+SqlDateTime")]
    struct SqlDateTime {
        implements {
            crate::System::Data::SqlTypes::INullable,
            crate::System::IComparable,
            crate::System::Xml::Serialization::IXmlSerializable,
        }
        fields {
            pub m_fNotNull: bool,
            pub m_day: i32,
            pub m_time: i32,
        }
        methods {
            inst fn CompareTo_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> i32 = "CompareTo";
            inst fn CompareTo_SqlDateTime1(value: crate::System::Data::SqlTypes::SqlDateTime) -> i32 = "CompareTo";
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn FromDateTime(value: crate::System::DateTime) -> crate::System::Data::SqlTypes::SqlDateTime;
            static fn FromTimeSpan(value: crate::System::TimeSpan) -> crate::System::Data::SqlTypes::SqlDateTime;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetXsdType(schemaSet: __il::Gc<crate::System::Xml::Schema::XmlSchemaSet>) -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            static fn GreaterThan(x: crate::System::Data::SqlTypes::SqlDateTime, y: crate::System::Data::SqlTypes::SqlDateTime) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn LessThan(x: crate::System::Data::SqlTypes::SqlDateTime, y: crate::System::Data::SqlTypes::SqlDateTime) -> crate::System::Data::SqlTypes::SqlBoolean;
            inst fn System_Xml_Serialization_IXmlSerializable_GetSchema() -> __il::Gc<crate::System::Xml::Schema::XmlSchema> = "System.Xml.Serialization.IXmlSerializable.GetSchema";
            inst fn System_Xml_Serialization_IXmlSerializable_ReadXml(reader: __il::Gc<crate::System::Xml::XmlReader>) = "System.Xml.Serialization.IXmlSerializable.ReadXml";
            inst fn System_Xml_Serialization_IXmlSerializable_WriteXml(writer: __il::Gc<crate::System::Xml::XmlWriter>) = "System.Xml.Serialization.IXmlSerializable.WriteXml";
            static fn ToDateTime(value: crate::System::Data::SqlTypes::SqlDateTime) -> crate::System::DateTime;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn ToTimeSpan(value: crate::System::Data::SqlTypes::SqlDateTime) -> crate::System::TimeSpan;
            inst fn _ctor_DateTime1(value: crate::System::DateTime) = ".ctor";
            inst fn _ctor__cordl_bool0(fNull: bool) = ".ctor";
            inst fn _ctor_i32_i32_2(dayTicks: i32, timeTicks: i32) = ".ctor";
            inst fn get_DayTicks() -> i32;
            inst fn get_IsNull() -> bool;
            inst fn get_TimeTicks() -> i32;
            inst fn get_Value() -> crate::System::DateTime;
            static fn op_Equality(x: crate::System::Data::SqlTypes::SqlDateTime, y: crate::System::Data::SqlTypes::SqlDateTime) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn op_GreaterThan(x: crate::System::Data::SqlTypes::SqlDateTime, y: crate::System::Data::SqlTypes::SqlDateTime) -> crate::System::Data::SqlTypes::SqlBoolean;
            static fn op_Implicit(value: crate::System::DateTime) -> crate::System::Data::SqlTypes::SqlDateTime;
            static fn op_LessThan(x: crate::System::Data::SqlTypes::SqlDateTime, y: crate::System::Data::SqlTypes::SqlDateTime) -> crate::System::Data::SqlTypes::SqlBoolean;
        }
    }
}
