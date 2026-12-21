use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+ShutdownResult")]
cordl_type! {
    #[il2cpp("LiteNetLib", "ShutdownResult")]
    enum ShutdownResult: i32 {
        None = 0i32,
        Success = 1i32,
        WasConnected = 2i32,
    }
}
