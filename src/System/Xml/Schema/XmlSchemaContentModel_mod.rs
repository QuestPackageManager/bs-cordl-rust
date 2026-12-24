use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaContentModel")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaContentModel", feature = "System+Xml+Schema+XmlSchemaContentModel")]
    class XmlSchemaContentModel: crate::System::Xml::Schema::XmlSchemaAnnotated, contract = XmlSchemaContentModel_Methods {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            abstract(14) fn get_Content() -> __il::Gc<crate::System::Xml::Schema::XmlSchemaContent>;
            abstract(15) fn set_Content(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaContent>);
        }
    }
}
