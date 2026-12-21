use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+OpenGLESVersion")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OpenGLESVersion")]
    enum OpenGLESVersion: i32 {
        None = 0i32,
        OpenGLES20 = 1i32,
        OpenGLES30 = 2i32,
        OpenGLES31 = 3i32,
        OpenGLES31AEP = 4i32,
        OpenGLES32 = 5i32,
    }
}
