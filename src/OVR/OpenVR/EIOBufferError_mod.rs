use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EIOBufferError")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EIOBufferError")]
    enum EIOBufferError: i32 {
        IOBuffer_InvalidArgument = 102i32,
        IOBuffer_InvalidHandle = 101i32,
        IOBuffer_OperationFailed = 100i32,
        IOBuffer_PathDoesNotExist = 104i32,
        IOBuffer_PathExists = 103i32,
        IOBuffer_Permission = 105i32,
        IOBuffer_Success = 0i32,
    }
}
