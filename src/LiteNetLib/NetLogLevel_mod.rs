use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+NetLogLevel")]
cordl_type! {
    #[il2cpp("LiteNetLib", "NetLogLevel")]
    enum NetLogLevel: i32 {
        Error = 1i32,
        Info = 3i32,
        Trace = 2i32,
        Warning = 0i32,
    }
}
