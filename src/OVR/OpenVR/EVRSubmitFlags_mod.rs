use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRSubmitFlags")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRSubmitFlags")]
    enum EVRSubmitFlags: i32 {
        Submit_Default = 0i32,
        Submit_GlRenderBuffer = 2i32,
        Submit_LensDistortionAlreadyApplied = 1i32,
        Submit_Reserved = 4i32,
        Submit_TextureWithDepth = 16i32,
        Submit_TextureWithPose = 8i32,
    }
}
