use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRRenderModelError")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRRenderModelError")]
    enum EVRRenderModelError: i32 {
        BufferTooSmall = 306i32,
        InvalidArg = 300i32,
        InvalidModel = 301i32,
        InvalidTexture = 400i32,
        Loading = 100i32,
        MultipleShapes = 303i32,
        MultipleTextures = 305i32,
        NoShapes = 302i32,
        None = 0i32,
        NotEnoughNormals = 307i32,
        NotEnoughTexCoords = 308i32,
        NotSupported = 200i32,
        TooManyVertices = 304i32,
    }
}
