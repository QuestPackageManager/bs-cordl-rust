use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Sockets+SocketOptionLevel")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "SocketOptionLevel")]
    enum SocketOptionLevel: i32 {
        IP = 0i32,
        IPv6 = 41i32,
        Socket = 65535i32,
        Tcp = 6i32,
        Udp = 17i32,
    }
}
