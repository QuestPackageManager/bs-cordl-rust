use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Sockets+SocketAsyncOperation")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "SocketAsyncOperation")]
    enum SocketAsyncOperation: i32 {
        Accept = 1i32,
        Connect = 2i32,
        Disconnect = 3i32,
        None = 0i32,
        Receive = 4i32,
        ReceiveFrom = 5i32,
        ReceiveMessageFrom = 6i32,
        Send = 7i32,
        SendPackets = 8i32,
        SendTo = 9i32,
    }
}
