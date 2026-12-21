use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+ETextureType")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "ETextureType")]
    enum ETextureType: i32 {
        DXGISharedHandle = 5i32,
        DirectX = 0i32,
        DirectX12 = 4i32,
        IOSurface = 3i32,
        Invalid = -1i32,
        Metal = 6i32,
        OpenGL = 1i32,
        Vulkan = 2i32,
    }
}
