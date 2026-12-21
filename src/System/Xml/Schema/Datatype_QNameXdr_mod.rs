use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Datatype_QNameXdr")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Datatype_QNameXdr", feature = "System+Xml+Schema+Datatype_QNameXdr")]
    class Datatype_QNameXdr: crate::System::Xml::Schema::Datatype_anySimpleType {
        methods {
            ctor fn New();
            virtual(6) fn ParseValue(s: __il::Gc<__il::Il2CppString>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, nsmgr: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor() = ".ctor";
            virtual(26) fn get_ListValueType() -> __il::Gc<crate::System::Type>;
            virtual(5) fn get_TokenizedType() -> crate::System::Xml::XmlTokenizedType;
            virtual(4) fn get_ValueType() -> __il::Gc<crate::System::Type>;
        }
    }
}
