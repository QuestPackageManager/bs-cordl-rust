use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaComplexContent")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaComplexContent", feature = "System+Xml+Schema+XmlSchemaComplexContent")]
    class XmlSchemaComplexContent: crate::System::Xml::Schema::XmlSchemaContentModel {
        fields {
            pub content: __il::Gc<crate::System::Xml::Schema::XmlSchemaContent>,
            pub isMixed: bool,
            pub hasMixedAttribute: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(14) fn get_Content() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaContent>;
            inst fn get_HasMixedAttribute() -> bool;
            inst fn get_IsMixed() -> bool;
            virtual(15) fn set_Content(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaContent>);
            inst fn set_IsMixed(value: bool);
        }
    }
}
