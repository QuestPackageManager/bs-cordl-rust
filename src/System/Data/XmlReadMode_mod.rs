use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+XmlReadMode")]
cordl_type! {
    #[il2cpp("System.Data", "XmlReadMode")]
    enum XmlReadMode: i32 {
        Auto = 0i32,
        DiffGram = 4i32,
        Fragment = 5i32,
        IgnoreSchema = 2i32,
        InferSchema = 3i32,
        InferTypedSchema = 6i32,
        ReadSchema = 1i32,
    }
}
