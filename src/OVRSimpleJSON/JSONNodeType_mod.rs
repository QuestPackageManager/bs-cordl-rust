use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSimpleJSON+JSONNodeType")]
cordl_type! {
    #[il2cpp("OVRSimpleJSON", "JSONNodeType")]
    enum JSONNodeType: i32 {
        Array = 1i32,
        Boolean = 6i32,
        Custom = 255i32,
        None = 7i32,
        NullValue = 5i32,
        Number = 4i32,
        Object = 2i32,
        String = 3i32,
    }
}
