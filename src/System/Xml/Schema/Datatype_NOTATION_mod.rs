use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Datatype_NOTATION")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Datatype_NOTATION", feature = "System+Xml+Schema+Datatype_NOTATION")]
    class Datatype_NOTATION: crate::System::Xml::Schema::Datatype_anySimpleType {
        methods {
            virtual(25) fn CreateValueConverter(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) -> __il::Gc<crate::System::Xml::Schema::XmlValueConverter>;
            ctor fn New();
            virtual(16) fn TryParseValue(s: __il::Gc<__il::Il2CppString>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, nsmgr: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>, typedValue: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> __il::Gc<crate::System::Exception>;
            virtual(22) fn VerifySchemaValid(notations: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>, caller: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            inst fn _ctor() = ".ctor";
            virtual(19) fn get_BuiltInWhitespaceFacet() -> crate::System::Xml::Schema::XmlSchemaWhiteSpace;
            virtual(18) fn get_FacetsChecker() -> __il::Gc<crate::System::Xml::Schema::FacetsChecker>;
            virtual(26) fn get_ListValueType() -> __il::Gc<crate::System::Type>;
            virtual(5) fn get_TokenizedType() -> crate::System::Xml::XmlTokenizedType;
            virtual(8) fn get_TypeCode() -> crate::System::Xml::Schema::XmlTypeCode;
            virtual(27) fn get_ValidRestrictionFlags() -> crate::System::Xml::Schema::RestrictionFlags;
            virtual(4) fn get_ValueType() -> __il::Gc<crate::System::Type>;
        }
    }
}
