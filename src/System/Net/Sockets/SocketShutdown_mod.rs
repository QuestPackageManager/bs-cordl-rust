use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Sockets+SocketShutdown")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "SocketShutdown")]
    enum SocketShutdown: i32 {
        Both = 2i32,
        Receive = 0i32,
        Send = 1i32,
    }
}
