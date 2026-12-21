use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaUse")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaUse")]
    enum XmlSchemaUse: i32 {
        None = 0i32,
        Optional = 1i32,
        Prohibited = 2i32,
        Required = 3i32,
    }
}
