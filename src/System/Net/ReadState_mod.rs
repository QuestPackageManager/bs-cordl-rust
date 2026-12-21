use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+ReadState")]
cordl_type! {
    #[il2cpp("System.Net", "ReadState")]
    enum ReadState: i32 {
        Aborted = 4i32,
        Content = 3i32,
        Headers = 2i32,
        None = 0i32,
        Status = 1i32,
    }
}
