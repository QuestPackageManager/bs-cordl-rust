use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+SchemaSerializationMode")]
cordl_type! {
    #[il2cpp("System.Data", "SchemaSerializationMode")]
    enum SchemaSerializationMode: i32 {
        ExcludeSchema = 2i32,
        IncludeSchema = 1i32,
    }
}
