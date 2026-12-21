use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Datatype_long")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Datatype_long", feature = "System+Xml+Schema+Datatype_long")]
    class Datatype_long: crate::System::Xml::Schema::Datatype_integer {
        methods {
            virtual(14) fn Compare(value1: __il::Gc<__il::Il2CppObject>, value2: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New();
            virtual(16) fn TryParseValue(s: __il::Gc<__il::Il2CppString>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, nsmgr: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>, typedValue: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> __il::Gc<crate::System::Exception>;
            inst fn _ctor() = ".ctor";
            virtual(18) fn get_FacetsChecker() -> __il::Gc<crate::System::Xml::Schema::FacetsChecker>;
            virtual(11) fn get_HasValueFacets() -> bool;
            virtual(26) fn get_ListValueType() -> __il::Gc<crate::System::Type>;
            virtual(8) fn get_TypeCode() -> crate::System::Xml::Schema::XmlTypeCode;
            virtual(4) fn get_ValueType() -> __il::Gc<crate::System::Type>;
        }
    }
}
