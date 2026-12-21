use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Datatype_doubleXdr")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Datatype_doubleXdr", feature = "System+Xml+Schema+Datatype_doubleXdr")]
    class Datatype_doubleXdr: crate::System::Xml::Schema::Datatype_double {
        methods {
            ctor fn New();
            virtual(6) fn ParseValue(s: __il::Gc<__il::Il2CppString>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, nsmgr: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor() = ".ctor";
        }
    }
}
