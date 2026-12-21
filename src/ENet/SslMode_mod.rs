use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ENet+SslMode")]
cordl_type! {
    #[il2cpp("ENet", "SslMode")]
    enum SslMode: i32 {
        Client = 2i32,
        None = 0i32,
        Server = 1i32,
    }
}
