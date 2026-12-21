use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Sockets+SocketFlags")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "SocketFlags")]
    enum SocketFlags: i32 {
        Broadcast = 1024i32,
        ControlDataTruncated = 512i32,
        DontRoute = 4i32,
        MaxIOVectorLength = 16i32,
        Multicast = 2048i32,
        None = 0i32,
        OutOfBand = 1i32,
        Partial = 32768i32,
        Peek = 2i32,
        Truncated = 256i32,
    }
}
