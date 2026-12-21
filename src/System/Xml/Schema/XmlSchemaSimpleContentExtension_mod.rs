use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaSimpleContentExtension")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaSimpleContentExtension", feature = "System+Xml+Schema+XmlSchemaSimpleContentExtension")]
    class XmlSchemaSimpleContentExtension: crate::System::Xml::Schema::XmlSchemaContent {
        fields {
            pub attributes: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>,
            pub anyAttribute: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>,
            pub baseTypeName: __il::Gc<crate::System::Xml::XmlQualifiedName>,
        }
        methods {
            ctor fn New();
            inst fn SetAttributes(newAttributes: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>);
            inst fn _ctor() = ".ctor";
            inst fn get_AnyAttribute() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>;
            inst fn get_Attributes() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>;
            inst fn get_BaseTypeName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn set_AnyAttribute(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>);
            inst fn set_BaseTypeName(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
        }
    }
}
