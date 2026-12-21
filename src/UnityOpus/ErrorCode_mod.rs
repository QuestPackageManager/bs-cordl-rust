use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityOpus+ErrorCode")]
cordl_type! {
    #[il2cpp("UnityOpus", "ErrorCode")]
    enum ErrorCode: i32 {
        AllocFail = -7i32,
        BadArg = -1i32,
        BufferTooSmall = -2i32,
        InternalError = -3i32,
        InvalidPacket = -4i32,
        InvalidState = -6i32,
        OK = 0i32,
        Unimplemented = -5i32,
    }
}
