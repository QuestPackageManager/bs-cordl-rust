use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+IXmlNamespaceResolver")]
cordl_type! {
    #[il2cpp("System.Xml", "IXmlNamespaceResolver", feature = "System+Xml+IXmlNamespaceResolver")]
    interface IXmlNamespaceResolver, contract = IXmlNamespaceResolver_Methods {
        methods {
            virtual(0) fn GetNamespacesInScope(scope: crate::System::Xml::XmlNamespaceScope) -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>;
            virtual(1) fn LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(2) fn LookupPrefix(namespaceName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
