use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Datatype_uuid")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Datatype_uuid", feature = "System+Xml+Schema+Datatype_uuid")]
    class Datatype_uuid: crate::System::Xml::Schema::Datatype_anySimpleType {
        methods {
            virtual(14) fn Compare(value1: __il::Gc<__il::Il2CppObject>, value2: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New();
            virtual(6) fn ParseValue(s: __il::Gc<__il::Il2CppString>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, nsmgr: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            virtual(16) fn TryParseValue(s: __il::Gc<__il::Il2CppString>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, nsmgr: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>, typedValue: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> __il::Gc<crate::System::Exception>;
            inst fn _ctor() = ".ctor";
            virtual(26) fn get_ListValueType() -> __il::Gc<crate::System::Type>;
            virtual(27) fn get_ValidRestrictionFlags() -> crate::System::Xml::Schema::RestrictionFlags;
            virtual(4) fn get_ValueType() -> __il::Gc<crate::System::Type>;
        }
    }
}
