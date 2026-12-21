use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LIV+SDK+Unity+TEXTURE_DEVICE")]
cordl_type! {
    #[il2cpp("LIV.SDK.Unity", "TEXTURE_DEVICE")]
    enum TEXTURE_DEVICE: u32 {
        DIRECTX = 2u32,
        METAL = 5u32,
        OPENGL = 3u32,
        RAW = 1u32,
        UNDEFINED = 0u32,
        VULKAN = 4u32,
    }
}
