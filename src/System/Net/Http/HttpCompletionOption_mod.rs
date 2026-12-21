use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+HttpCompletionOption")]
cordl_type! {
    #[il2cpp("System.Net.Http", "HttpCompletionOption")]
    enum HttpCompletionOption: i32 {
        ResponseContentRead = 0i32,
        ResponseHeadersRead = 1i32,
    }
}
