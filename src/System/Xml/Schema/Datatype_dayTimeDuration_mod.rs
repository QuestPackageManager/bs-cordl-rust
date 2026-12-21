use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Datatype_dayTimeDuration")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Datatype_dayTimeDuration", feature = "System+Xml+Schema+Datatype_dayTimeDuration")]
    class Datatype_dayTimeDuration: crate::System::Xml::Schema::Datatype_duration {
        methods {
            ctor fn New();
            virtual(16) fn TryParseValue(s: __il::Gc<__il::Il2CppString>, nameTable: __il::Gc<crate::System::Xml::XmlNameTable>, nsmgr: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>, typedValue: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> __il::Gc<crate::System::Exception>;
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_TypeCode() -> crate::System::Xml::Schema::XmlTypeCode;
        }
    }
}
