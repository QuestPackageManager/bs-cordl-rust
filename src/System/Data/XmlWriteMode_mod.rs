use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+XmlWriteMode")]
cordl_type! {
    #[il2cpp("System.Data", "XmlWriteMode")]
    enum XmlWriteMode: i32 {
        DiffGram = 2i32,
        IgnoreSchema = 1i32,
        WriteSchema = 0i32,
    }
}
