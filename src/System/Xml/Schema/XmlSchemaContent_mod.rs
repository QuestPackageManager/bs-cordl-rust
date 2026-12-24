use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaContent")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaContent", feature = "System+Xml+Schema+XmlSchemaContent")]
    class XmlSchemaContent: crate::System::Xml::Schema::XmlSchemaAnnotated, contract = XmlSchemaContent_Methods {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
