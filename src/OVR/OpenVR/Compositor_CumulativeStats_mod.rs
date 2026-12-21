use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+Compositor_CumulativeStats")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "Compositor_CumulativeStats", feature = "OVR+OpenVR+Compositor_CumulativeStats")]
    struct Compositor_CumulativeStats {
        fields {
            pub m_nPid: u32,
            pub m_nNumFramePresents: u32,
            pub m_nNumDroppedFrames: u32,
            pub m_nNumReprojectedFrames: u32,
            pub m_nNumFramePresentsOnStartup: u32,
            pub m_nNumDroppedFramesOnStartup: u32,
            pub m_nNumReprojectedFramesOnStartup: u32,
            pub m_nNumLoading: u32,
            pub m_nNumFramePresentsLoading: u32,
            pub m_nNumDroppedFramesLoading: u32,
            pub m_nNumReprojectedFramesLoading: u32,
            pub m_nNumTimedOut: u32,
            pub m_nNumFramePresentsTimedOut: u32,
            pub m_nNumDroppedFramesTimedOut: u32,
            pub m_nNumReprojectedFramesTimedOut: u32,
        }
    }
}
