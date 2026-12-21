use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Datatype_NCName")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Datatype_NCName", feature = "System+Xml+Schema+Datatype_NCName")]
    class Datatype_NCName: crate::System::Xml::Schema::Datatype_Name {
        methods {
            ctor fn New();
            virtual(16) fn TryParseValue(s: __il::Gc<__il::Il2CppString>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, nsmgr: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>, typedValue: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> __il::Gc<crate::System::Exception>;
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_TypeCode() -> crate::System::Xml::Schema::XmlTypeCode;
        }
    }
}
