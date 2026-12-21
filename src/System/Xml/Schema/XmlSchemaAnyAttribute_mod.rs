use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaAnyAttribute")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaAnyAttribute", feature = "System+Xml+Schema+XmlSchemaAnyAttribute")]
    class XmlSchemaAnyAttribute: crate::System::Xml::Schema::XmlSchemaAnnotated {
        fields {
            pub ns: __il::Gc<__il::Il2CppString>,
            pub processContents: crate::System::Xml::Schema::XmlSchemaContentProcessing,
            pub namespaceList: __il::Gc<crate::System::Xml::Schema::NamespaceList>,
        }
        methods {
            inst fn Allows(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> bool;
            inst fn BuildNamespaceList(targetNamespace: __il::Gc<__il::Il2CppString>);
            inst fn BuildNamespaceListV1Compat(targetNamespace: __il::Gc<__il::Il2CppString>);
            static fn Intersection(o1: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>, o2: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>, v1Compat: bool) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>;
            static fn IsSubset(sub: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>, _cordl_super: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>) -> bool;
            ctor fn New();
            static fn Union(o1: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>, o2: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>, v1Compat: bool) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>;
            inst fn _ctor() = ".ctor";
            inst fn get_NamespaceList() -> __il::Gc<crate::System::Xml::Schema::NamespaceList>;
            inst fn get_ProcessContents() -> crate::System::Xml::Schema::XmlSchemaContentProcessing;
            inst fn get_ProcessContentsCorrect() -> crate::System::Xml::Schema::XmlSchemaContentProcessing;
            inst fn set_Namespace(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ProcessContents(value: crate::System::Xml::Schema::XmlSchemaContentProcessing);
        }
    }
}
