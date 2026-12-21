use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaContentType")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaContentType")]
    enum XmlSchemaContentType: i32 {
        ElementOnly = 2i32,
        Empty = 1i32,
        Mixed = 3i32,
        TextOnly = 0i32,
    }
}
