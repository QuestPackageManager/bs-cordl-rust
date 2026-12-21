use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlMiscConverter")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlMiscConverter", feature = "System+Xml+Schema+XmlMiscConverter")]
    class XmlMiscConverter: crate::System::Xml::Schema::XmlBaseConverter {
        methods {
            inst fn ChangeTypeWildcardDestination(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ChangeTypeWildcardSource(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            virtual(61) fn ChangeType_Il2CppObject1(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(59) fn ChangeType_Il2CppString0(value: __il::Gc<__il::Il2CppString>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            static fn Create(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) -> __il::Gc<crate::System::Xml::Schema::XmlValueConverter>;
            ctor fn New(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>);
            virtual(52) fn ToString(value: __il::Gc<__il::Il2CppObject>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) = ".ctor";
        }
    }
}
