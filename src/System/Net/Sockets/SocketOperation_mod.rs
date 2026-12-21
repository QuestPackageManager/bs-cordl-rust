use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Sockets+SocketOperation")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "SocketOperation")]
    enum SocketOperation: i32 {
        Accept = 0i32,
        AcceptReceive = 9i32,
        Connect = 1i32,
        Disconnect = 8i32,
        Receive = 2i32,
        ReceiveFrom = 3i32,
        ReceiveGeneric = 10i32,
        RecvJustCallback = 6i32,
        Send = 4i32,
        SendGeneric = 11i32,
        SendJustCallback = 7i32,
        SendTo = 5i32,
    }
}
