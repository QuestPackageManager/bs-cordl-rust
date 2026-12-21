use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaSimpleType")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaSimpleType", feature = "System+Xml+Schema+XmlSchemaSimpleType")]
    class XmlSchemaSimpleType: crate::System::Xml::Schema::XmlSchemaType {
        fields {
            pub content: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleTypeContent>,
        }
        methods {
            virtual(13) fn Clone() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Content() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleTypeContent>;
            inst fn set_Content(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaSimpleTypeContent>);
        }
    }
}
