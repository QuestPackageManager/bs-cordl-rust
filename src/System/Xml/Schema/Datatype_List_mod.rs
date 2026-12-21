use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Datatype_List")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Datatype_List", feature = "System+Xml+Schema+Datatype_List")]
    class Datatype_List: crate::System::Xml::Schema::Datatype_anySimpleType {
        fields {
            pub itemType: __il::Gc<crate::System::Xml::Schema::DatatypeImplementation>,
            pub minListSize: i32,
        }
        methods {
            virtual(14) fn Compare(value1: __il::Gc<__il::Il2CppObject>, value2: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(25) fn CreateValueConverter(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) -> __il::Gc<crate::System::Xml::Schema::XmlValueConverter>;
            ctor fn New(_cordl_type: __il::Gc<crate::System::Xml::Schema::DatatypeImplementation>, minListSize: i32);
            virtual(17) fn TryParseValue_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, namespaceResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>, typedValue: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> __il::Gc<crate::System::Exception> = "TryParseValue";
            virtual(16) fn TryParseValue_Il2CppString1(s: __il::Gc<__il::Il2CppString>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, nsmgr: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>, typedValue: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> __il::Gc<crate::System::Exception> = "TryParseValue";
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Xml::Schema::DatatypeImplementation>, minListSize: i32) = ".ctor";
            virtual(18) fn get_FacetsChecker() -> __il::Gc<crate::System::Xml::Schema::FacetsChecker>;
            inst fn get_ItemType() -> __il::Gc<crate::System::Xml::Schema::DatatypeImplementation>;
            virtual(26) fn get_ListValueType() -> __il::Gc<crate::System::Type>;
            virtual(5) fn get_TokenizedType() -> crate::System::Xml::XmlTokenizedType;
            virtual(8) fn get_TypeCode() -> crate::System::Xml::Schema::XmlTypeCode;
            virtual(27) fn get_ValidRestrictionFlags() -> crate::System::Xml::Schema::RestrictionFlags;
            virtual(4) fn get_ValueType() -> __il::Gc<crate::System::Type>;
        }
    }
}
