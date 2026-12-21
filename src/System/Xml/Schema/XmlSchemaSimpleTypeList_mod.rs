use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaSimpleTypeList")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaSimpleTypeList", feature = "System+Xml+Schema+XmlSchemaSimpleTypeList")]
    class XmlSchemaSimpleTypeList: crate::System::Xml::Schema::XmlSchemaSimpleTypeContent {
        fields {
            pub itemTypeName: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub itemType: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>,
            pub baseItemType: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>,
        }
        methods {
            virtual(13) fn Clone() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_BaseItemType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>;
            inst fn get_ItemType() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>;
            inst fn get_ItemTypeName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn set_BaseItemType(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>);
            inst fn set_ItemType(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleType>);
            inst fn set_ItemTypeName(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
        }
    }
}
