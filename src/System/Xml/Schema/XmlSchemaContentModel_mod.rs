use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaContentModel")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaContentModel", feature = "System+Xml+Schema+XmlSchemaContentModel")]
    class XmlSchemaContentModel: crate::System::Xml::Schema::XmlSchemaAnnotated {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(14) fn get_Content() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaContent>;
            virtual(15) fn set_Content(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaContent>);
        }
    }
}
