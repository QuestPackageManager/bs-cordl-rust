use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IOOperation")]
cordl_type! {
    #[il2cpp("System", "IOOperation")]
    enum IOOperation: i32 {
        Read = 1i32,
        Write = 2i32,
    }
}
