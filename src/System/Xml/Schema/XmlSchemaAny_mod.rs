use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaAny")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaAny", feature = "System+Xml+Schema+XmlSchemaAny")]
    class XmlSchemaAny: crate::System::Xml::Schema::XmlSchemaParticle {
        fields {
            pub ns: __il::Gc<__il::Il2CppString>,
            pub processContents: crate::System::Xml::Schema::XmlSchemaContentProcessing,
            pub namespaceList: __il::Gc<crate::System::Xml::Schema::NamespaceList>,
        }
        methods {
            inst fn Allows(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> bool;
            inst fn BuildNamespaceList(targetNamespace: __il::Gc<__il::Il2CppString>);
            inst fn BuildNamespaceListV1Compat(targetNamespace: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(15) fn get_NameString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Namespace() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NamespaceList() -> __il::Gc<crate::System::Xml::Schema::NamespaceList>;
            inst fn get_ProcessContentsCorrect() -> crate::System::Xml::Schema::XmlSchemaContentProcessing;
            inst fn get_ResolvedNamespace() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Namespace(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ProcessContents(value: crate::System::Xml::Schema::XmlSchemaContentProcessing);
        }
    }
}
