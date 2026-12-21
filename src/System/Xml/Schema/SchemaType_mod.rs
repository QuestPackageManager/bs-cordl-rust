use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+SchemaType")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "SchemaType")]
    enum SchemaType: i32 {
        DTD = 1i32,
        None = 0i32,
        XDR = 2i32,
        XSD = 3i32,
    }
}
