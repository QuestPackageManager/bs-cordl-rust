use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+SaveOptions")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "SaveOptions")]
    enum SaveOptions: i32 {
        DisableFormatting = 1i32,
        None = 0i32,
        OmitDuplicateNamespaces = 2i32,
    }
}
