use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+HttpHeaderKind")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "HttpHeaderKind")]
    enum HttpHeaderKind: i32 {
        Content = 4i32,
        None = 0i32,
        Request = 1i32,
        Response = 2i32,
    }
}
