use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaSimpleContentRestriction")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaSimpleContentRestriction", feature = "System+Xml+Schema+XmlSchemaSimpleContentRestriction")]
    class XmlSchemaSimpleContentRestriction: crate::System::Xml::Schema::XmlSchemaContent {
        fields {
            pub baseTypeName: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub baseType: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>,
            pub facets: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>,
            pub attributes: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>,
            pub anyAttribute: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>,
        }
        methods {
            ctor fn New();
            inst fn SetAttributes(newAttributes: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>);
            inst fn _ctor() = ".ctor";
            inst fn get_AnyAttribute() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>;
            inst fn get_Attributes() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>;
            inst fn get_BaseType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>;
            inst fn get_BaseTypeName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn get_Facets() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>;
            inst fn set_AnyAttribute(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnyAttribute>);
            inst fn set_BaseType(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>);
            inst fn set_BaseTypeName(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
        }
    }
}
