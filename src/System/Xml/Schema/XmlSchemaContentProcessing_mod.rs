use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaContentProcessing")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaContentProcessing")]
    enum XmlSchemaContentProcessing: i32 {
        Lax = 2i32,
        None = 0i32,
        Skip = 1i32,
        Strict = 3i32,
    }
}
