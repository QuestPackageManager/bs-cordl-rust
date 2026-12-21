use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaKey")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaKey", feature = "System+Xml+Schema+XmlSchemaKey")]
    class XmlSchemaKey: crate::System::Xml::Schema::XmlSchemaIdentityConstraint {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
