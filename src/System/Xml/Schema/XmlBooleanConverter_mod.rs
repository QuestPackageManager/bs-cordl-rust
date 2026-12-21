use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlBooleanConverter")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlBooleanConverter", feature = "System+Xml+Schema+XmlBooleanConverter")]
    class XmlBooleanConverter: crate::System::Xml::Schema::XmlBaseConverter {
        methods {
            virtual(61) fn ChangeType_Il2CppObject_IXmlNamespaceResolver2(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(59) fn ChangeType_Il2CppString_IXmlNamespaceResolver1(value: __il::Gc<__il::Il2CppString>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            virtual(53) fn ChangeType__cordl_bool0(value: bool, destinationType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ChangeType";
            static fn Create(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) -> __il::Gc<crate::System::Xml::Schema::XmlValueConverter>;
            ctor fn New(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>);
            virtual(9) fn ToBoolean_Il2CppObject1(value: __il::Gc<__il::Il2CppObject>) -> bool = "ToBoolean";
            virtual(8) fn ToBoolean_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> bool = "ToBoolean";
            virtual(52) fn ToString_Il2CppObject_IXmlNamespaceResolver1(value: __il::Gc<__il::Il2CppObject>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppString> = "ToString";
            virtual(43) fn ToString__cordl_bool0(value: bool) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) = ".ctor";
        }
    }
}
