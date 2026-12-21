use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaValidity")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaValidity")]
    enum XmlSchemaValidity: i32 {
        Invalid = 2i32,
        NotKnown = 0i32,
        Valid = 1i32,
    }
}
