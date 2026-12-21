use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+SecurityProtocolType")]
cordl_type! {
    #[il2cpp("System.Net", "SecurityProtocolType")]
    enum SecurityProtocolType: i32 {
        Ssl3 = 48i32,
        SystemDefault = 0i32,
        Tls = 192i32,
        Tls11 = 768i32,
        Tls12 = 3072i32,
        Tls13 = 12288i32,
    }
}
