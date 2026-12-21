use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlAnyListConverter")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlAnyListConverter", feature = "System+Xml+Schema+XmlAnyListConverter")]
    class XmlAnyListConverter: crate::System::Xml::Schema::XmlListConverter {
        methods {
            virtual(61) fn ChangeType(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(atomicConverter: __il::Gc<crate::System::Xml::Schema::XmlBaseConverter>);
            inst fn _ctor(atomicConverter: __il::Gc<crate::System::Xml::Schema::XmlBaseConverter>) = ".ctor";
        }
    }
}
