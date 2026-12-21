use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Datatype_dateTimeBase")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Datatype_dateTimeBase", feature = "System+Xml+Schema+Datatype_dateTimeBase")]
    class Datatype_dateTimeBase: crate::System::Xml::Schema::Datatype_anySimpleType {
        fields {
            pub dateTimeFlags: crate::System::Xml::Schema::XsdDateTimeFlags,
        }
        methods {
            virtual(14) fn Compare(value1: __il::Gc<__il::Il2CppObject>, value2: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(25) fn CreateValueConverter(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) -> __il::Gc<crate::System::Xml::Schema::XmlValueConverter>;
            ctor fn New(dateTimeFlags: crate::System::Xml::Schema::XsdDateTimeFlags);
            virtual(16) fn TryParseValue(s: __il::Gc<__il::Il2CppString>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, nsmgr: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>, typedValue: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> __il::Gc<crate::System::Exception>;
            inst fn _ctor(dateTimeFlags: crate::System::Xml::Schema::XsdDateTimeFlags) = ".ctor";
            virtual(19) fn get_BuiltInWhitespaceFacet() -> crate::System::Xml::Schema::XmlSchemaWhiteSpace;
            virtual(18) fn get_FacetsChecker() -> __il::Gc<crate::System::Xml::Schema::FacetsChecker>;
            virtual(26) fn get_ListValueType() -> __il::Gc<crate::System::Type>;
            virtual(8) fn get_TypeCode() -> crate::System::Xml::Schema::XmlTypeCode;
            virtual(27) fn get_ValidRestrictionFlags() -> crate::System::Xml::Schema::RestrictionFlags;
            virtual(4) fn get_ValueType() -> __il::Gc<crate::System::Type>;
        }
    }
}
