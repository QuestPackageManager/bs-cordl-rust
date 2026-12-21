use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Sockets+TransmitFileOptions")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "TransmitFileOptions")]
    enum TransmitFileOptions: i32 {
        Disconnect = 1i32,
        ReuseSocket = 2i32,
        UseDefaultWorkerThread = 0i32,
        UseKernelApc = 32i32,
        UseSystemThread = 16i32,
        WriteBehind = 4i32,
    }
}
