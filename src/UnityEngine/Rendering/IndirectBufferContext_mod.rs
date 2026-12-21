use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IndirectBufferContext")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IndirectBufferContext", feature = "UnityEngine+Rendering+IndirectBufferContext")]
    struct IndirectBufferContext {
        fields {
            pub cullingJobHandle: crate::Unity::Jobs::JobHandle,
            pub bufferState: crate::UnityEngine::Rendering::IndirectBufferContext_BufferState,
            pub occluderVersion: i32,
            pub subviewMask: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+IndirectBufferContext+BufferState")]
            pub BufferState = crate::UnityEngine::Rendering::IndirectBufferContext_BufferState;
        }
        methods {
            inst fn Matches(bufferState: crate::UnityEngine::Rendering::IndirectBufferContext_BufferState, occluderVersion: i32, subviewMask: i32) -> bool;
            inst fn _ctor(cullingJobHandle: crate::Unity::Jobs::JobHandle) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IndirectBufferContext+BufferState")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IndirectBufferContext/BufferState")]
    enum IndirectBufferContext_BufferState: i32 {
        AllInstancesOcclusionTested = 3i32,
        NoOcclusionTest = 2i32,
        OccludedInstancesReTested = 4i32,
        Pending = 0i32,
        Zeroed = 1i32,
    }
}
