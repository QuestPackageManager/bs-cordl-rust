use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlAsyncCheckReaderWithLineInfoNS")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlAsyncCheckReaderWithLineInfoNS", feature = "System+Xml+XmlAsyncCheckReaderWithLineInfoNS")]
    class XmlAsyncCheckReaderWithLineInfoNS: crate::System::Xml::XmlAsyncCheckReaderWithLineInfo {
        implements {
            crate::System::Xml::IXmlNamespaceResolver,
        }
        fields {
            pub readerAsIXmlNamespaceResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>,
        }
        methods {
            ctor fn New(reader: __il::Gc<crate::System::Xml::XmlReader>);
            inst fn System_Xml_IXmlNamespaceResolver_GetNamespacesInScope(scope: crate::System::Xml::XmlNamespaceScope) -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>> = "System.Xml.IXmlNamespaceResolver.GetNamespacesInScope";
            inst fn System_Xml_IXmlNamespaceResolver_LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "System.Xml.IXmlNamespaceResolver.LookupNamespace";
            inst fn System_Xml_IXmlNamespaceResolver_LookupPrefix(namespaceName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "System.Xml.IXmlNamespaceResolver.LookupPrefix";
            inst fn _ctor(reader: __il::Gc<crate::System::Xml::XmlReader>) = ".ctor";
        }
    }
}
