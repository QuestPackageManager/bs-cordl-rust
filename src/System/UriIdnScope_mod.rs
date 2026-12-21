use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+UriIdnScope")]
cordl_type! {
    #[il2cpp("System", "UriIdnScope")]
    enum UriIdnScope: i32 {
        All = 2i32,
        AllExceptIntranet = 1i32,
        None = 0i32,
    }
}
