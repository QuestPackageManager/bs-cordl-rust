use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Schema+JsonSchemaType")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Schema", "JsonSchemaType")]
    enum JsonSchemaType: i32 {
        Any = 127i32,
        Array = 32i32,
        Boolean = 8i32,
        Float = 2i32,
        Integer = 4i32,
        None = 0i32,
        Null = 64i32,
        Object = 16i32,
        String = 1i32,
    }
}
