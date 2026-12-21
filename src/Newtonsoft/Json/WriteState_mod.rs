use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+WriteState")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "WriteState")]
    enum WriteState: i32 {
        Array = 3i32,
        Closed = 1i32,
        Constructor = 4i32,
        Error = 0i32,
        Object = 2i32,
        Property = 5i32,
        Start = 6i32,
    }
}
