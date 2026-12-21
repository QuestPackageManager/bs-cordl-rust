use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaValidationFlags")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaValidationFlags")]
    enum XmlSchemaValidationFlags: i32 {
        AllowXmlAttributes = 16i32,
        None = 0i32,
        ProcessIdentityConstraints = 8i32,
        ProcessInlineSchema = 1i32,
        ProcessSchemaLocation = 2i32,
        ReportValidationWarnings = 4i32,
    }
}
