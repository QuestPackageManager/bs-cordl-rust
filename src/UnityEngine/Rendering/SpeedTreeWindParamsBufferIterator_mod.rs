use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SpeedTreeWindParamsBufferIterator")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SpeedTreeWindParamsBufferIterator", feature = "UnityEngine+Rendering+SpeedTreeWindParamsBufferIterator")]
    struct SpeedTreeWindParamsBufferIterator {
        fields {
            pub bufferPtr: crate::System::IntPtr,
            pub uintParamOffsets: crate::UnityEngine::Rendering::SpeedTreeWindParamsBufferIterator__uintParamOffsets_e__FixedBuffer,
            pub uintStride: i32,
            pub elementOffset: i32,
            pub elementsCount: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+SpeedTreeWindParamsBufferIterator+_uintParamOffsets_e__FixedBuffer")]
            pub _uintParamOffsets_e__FixedBuffer = crate::UnityEngine::Rendering::SpeedTreeWindParamsBufferIterator__uintParamOffsets_e__FixedBuffer;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+SpeedTreeWindParamsBufferIterator+_uintParamOffsets_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SpeedTreeWindParamsBufferIterator/<uintParamOffsets>e__FixedBuffer", feature = "UnityEngine+Rendering+SpeedTreeWindParamsBufferIterator+_uintParamOffsets_e__FixedBuffer")]
    struct SpeedTreeWindParamsBufferIterator__uintParamOffsets_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: i32,
            __cordl_padding: crate::__cordl::Padding<60, u8>,
        }
    }
}
