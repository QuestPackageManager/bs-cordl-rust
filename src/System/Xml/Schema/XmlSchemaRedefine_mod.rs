use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaRedefine")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaRedefine", feature = "System+Xml+Schema+XmlSchemaRedefine")]
    class XmlSchemaRedefine: crate::System::Xml::Schema::XmlSchemaExternal {
        fields {
            pub items: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>,
            pub attributeGroups: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub types: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
            pub groups: __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>,
        }
        methods {
            virtual(10) fn AddAnnotation(annotation: __il::Gc<crate::System::Xml::Schema::XmlSchemaAnnotation>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_AttributeGroups() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>;
            inst fn get_Groups() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>;
            inst fn get_Items() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectCollection>;
            inst fn get_SchemaTypes() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObjectTable>;
        }
    }
}
