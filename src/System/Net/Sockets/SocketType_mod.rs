use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Sockets+SocketType")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "SocketType")]
    enum SocketType: i32 {
        Dgram = 2i32,
        Raw = 3i32,
        Rdm = 4i32,
        Seqpacket = 5i32,
        Stream = 1i32,
        Unknown = -1i32,
    }
}
