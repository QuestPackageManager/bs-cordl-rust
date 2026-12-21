use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+DriverDirectMode_FrameTiming")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "DriverDirectMode_FrameTiming", feature = "OVR+OpenVR+DriverDirectMode_FrameTiming")]
    struct DriverDirectMode_FrameTiming {
        fields {
            pub m_nSize: u32,
            pub m_nNumFramePresents: u32,
            pub m_nNumMisPresented: u32,
            pub m_nNumDroppedFrames: u32,
            pub m_nReprojectionFlags: u32,
        }
    }
}
