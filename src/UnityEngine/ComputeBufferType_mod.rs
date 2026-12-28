use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ComputeBufferType")]
cordl_type! {
    #[il2cpp("UnityEngine", "ComputeBufferType")]
    enum ComputeBufferType: i32 {
        Default = 0i32,
        Raw = 1i32,
        Append = 2i32,
        Counter = 4i32,
        Constant = 8i32,
        Structured = 16i32,
        DrawIndirect = 256i32,
        GPUMemory = 512i32,
        ;
        IndirectArguments = DrawIndirect,
    }
}
