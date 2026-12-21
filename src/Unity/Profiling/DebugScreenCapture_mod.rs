use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+DebugScreenCapture")]
cordl_type! {
    #[il2cpp("Unity.Profiling", "DebugScreenCapture", feature = "Unity+Profiling+DebugScreenCapture")]
    struct DebugScreenCapture {
        fields {
            pub _RawImageDataReference_k__BackingField: crate::Unity::Collections::NativeArray_1<u8>,
            pub _ImageFormat_k__BackingField: crate::UnityEngine::TextureFormat,
            pub _Width_k__BackingField: i32,
            pub _Height_k__BackingField: i32,
        }
        methods {
            inst fn set_Height(value: i32);
            inst fn set_ImageFormat(value: crate::UnityEngine::TextureFormat);
            inst fn set_RawImageDataReference(value: crate::Unity::Collections::NativeArray_1<u8>);
            inst fn set_Width(value: i32);
        }
    }
}
