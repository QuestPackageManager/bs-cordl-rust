use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaUnique")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaUnique", feature = "System+Xml+Schema+XmlSchemaUnique")]
    class XmlSchemaUnique: crate::System::Xml::Schema::XmlSchemaIdentityConstraint {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
