use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Datatype_fixed")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Datatype_fixed", feature = "System+Xml+Schema+Datatype_fixed")]
    class Datatype_fixed: crate::System::Xml::Schema::Datatype_decimal {
        methods {
            ctor fn New();
            virtual(6) fn ParseValue(s: __il::Gc<__il::Il2CppString>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, nsmgr: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            virtual(16) fn TryParseValue(s: __il::Gc<__il::Il2CppString>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, nsmgr: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>, typedValue: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> __il::Gc<crate::System::Exception>;
            inst fn _ctor() = ".ctor";
        }
    }
}
