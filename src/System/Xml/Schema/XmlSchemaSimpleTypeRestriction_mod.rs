use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaSimpleTypeRestriction")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaSimpleTypeRestriction", feature = "System+Xml+Schema+XmlSchemaSimpleTypeRestriction")]
    class XmlSchemaSimpleTypeRestriction: crate::System::Xml::Schema::XmlSchemaSimpleTypeContent {
        fields {
            pub baseTypeName: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub baseType: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>,
            pub facets: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>,
        }
        methods {
            virtual(13) fn Clone() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_BaseType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>;
            inst fn get_BaseTypeName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn get_Facets() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>;
            inst fn set_BaseType(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>);
            inst fn set_BaseTypeName(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
        }
    }
}
