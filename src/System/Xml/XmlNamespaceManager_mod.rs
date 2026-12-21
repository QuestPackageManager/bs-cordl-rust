use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlNamespaceManager")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlNamespaceManager", feature = "System+Xml+XmlNamespaceManager")]
    class XmlNamespaceManager: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerable,
            crate::System::Xml::IXmlNamespaceResolver,
        }
        fields {
            pub nsdecls: __il::Gc<__il::Il2CppArray<crate::System::Xml::XmlNamespaceManager_NamespaceDeclaration>>,
            pub lastDecl: i32,
            pub nameTable: __il::Gc<crate::System::Xml::XmlNameTable>,
            pub scopeId: i32,
            pub hashTable: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, i32>>,
            pub useHashtable: bool,
            pub xml: __il::Gc<__il::Il2CppString>,
            pub xmlNs: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "System+Xml+XmlNamespaceManager+NamespaceDeclaration")]
            pub NamespaceDeclaration = crate::System::Xml::XmlNamespaceManager_NamespaceDeclaration;
        }
        methods {
            virtual(12) fn AddNamespace(prefix: __il::Gc<__il::Il2CppString>, uri: __il::Gc<__il::Il2CppString>);
            virtual(14) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            virtual(15) fn GetNamespacesInScope(scope: crate::System::Xml::XmlNamespaceScope) -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>;
            virtual(16) fn LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn LookupNamespaceDecl(prefix: __il::Gc<__il::Il2CppString>) -> i32;
            virtual(17) fn LookupPrefix(uri: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New_0();
            ctor fn New_XmlNameTable1(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>);
            virtual(11) fn PopScope() -> bool;
            virtual(10) fn PushScope();
            virtual(13) fn RemoveNamespace(prefix: __il::Gc<__il::Il2CppString>, uri: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_XmlNameTable1(nameTable: __il::Gc<crate::System::Xml::XmlNameTable>) = ".ctor";
            virtual(9) fn get_DefaultNamespace() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlNamespaceManager+NamespaceDeclaration")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlNamespaceManager/NamespaceDeclaration", feature = "System+Xml+XmlNamespaceManager+NamespaceDeclaration")]
    struct XmlNamespaceManager_NamespaceDeclaration {
        fields {
            pub prefix: __il::Gc<__il::Il2CppString>,
            pub uri: __il::Gc<__il::Il2CppString>,
            pub scopeId: i32,
            pub previousNsIndex: i32,
        }
        methods {
            inst fn Set(prefix: __il::Gc<__il::Il2CppString>, uri: __il::Gc<__il::Il2CppString>, scopeId: i32, previousNsIndex: i32);
        }
    }
}
