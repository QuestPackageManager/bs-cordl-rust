use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RenderBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine", "RenderBuffer", feature = "UnityEngine+RenderBuffer")]
    struct RenderBuffer {
        fields {
            pub m_RenderTextureInstanceID: i32,
            pub m_BufferPtr: crate::System::IntPtr,
        }
    }
}
