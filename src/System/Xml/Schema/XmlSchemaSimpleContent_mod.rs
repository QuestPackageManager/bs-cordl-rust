use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaSimpleContent")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaSimpleContent", feature = "System+Xml+Schema+XmlSchemaSimpleContent")]
    class XmlSchemaSimpleContent: crate::System::Xml::Schema::XmlSchemaContentModel {
        fields {
            pub content: __il::Gc<crate::System::Xml::Schema::XmlSchemaContent>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(14) fn get_Content() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaContent>;
            virtual(15) fn set_Content(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaContent>);
        }
    }
}
