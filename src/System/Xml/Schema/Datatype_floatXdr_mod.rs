use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Datatype_floatXdr")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Datatype_floatXdr", feature = "System+Xml+Schema+Datatype_floatXdr")]
    class Datatype_floatXdr: crate::System::Xml::Schema::Datatype_float {
        methods {
            ctor fn New();
            virtual(6) fn ParseValue(s: __il::Gc<__il::Il2CppString>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, nsmgr: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor() = ".ctor";
        }
    }
}
