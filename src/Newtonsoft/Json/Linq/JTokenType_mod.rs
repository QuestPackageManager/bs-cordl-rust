use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JTokenType")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "JTokenType")]
    enum JTokenType: i32 {
        Array = 2i32,
        Boolean = 9i32,
        Bytes = 14i32,
        Comment = 5i32,
        Constructor = 3i32,
        Date = 12i32,
        Float = 7i32,
        Guid = 15i32,
        Integer = 6i32,
        None = 0i32,
        Null = 10i32,
        Object = 1i32,
        Property = 4i32,
        Raw = 13i32,
        String = 8i32,
        TimeSpan = 17i32,
        Undefined = 11i32,
        Uri = 16i32,
    }
}
