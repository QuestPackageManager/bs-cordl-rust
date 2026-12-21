use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlUnionConverter")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlUnionConverter", feature = "System+Xml+Schema+XmlUnionConverter")]
    class XmlUnionConverter: crate::System::Xml::Schema::XmlBaseConverter {
        fields {
            pub converters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::XmlValueConverter>>>,
            pub hasAtomicMember: bool,
            pub hasListMember: bool,
        }
        methods {
            virtual(61) fn ChangeType(value: __il::Gc<__il::Il2CppObject>, destinationType: __il::Gc<crate::System::Type>, nsResolver: __il::Gc<crate::System::Xml::IXmlNamespaceResolver>) -> __il::Gc<__il::Il2CppObject>;
            static fn Create(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) -> __il::Gc<crate::System::Xml::Schema::XmlValueConverter>;
            ctor fn New(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>);
            inst fn _ctor(schemaType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>) = ".ctor";
        }
    }
}
