use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Authentication+SslProtocols")]
cordl_type! {
    #[il2cpp("System.Security.Authentication", "SslProtocols")]
    enum SslProtocols: i32 {
        Default = 240i32,
        None = 0i32,
        Ssl2 = 12i32,
        Ssl3 = 48i32,
        Tls = 192i32,
        Tls11 = 768i32,
        Tls12 = 3072i32,
        Tls13 = 12288i32,
    }
}
