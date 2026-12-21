use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Sockets+SelectMode")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "SelectMode")]
    enum SelectMode: i32 {
        SelectError = 2i32,
        SelectRead = 0i32,
        SelectWrite = 1i32,
    }
}
