use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+Compositor_FrameTiming")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "Compositor_FrameTiming", feature = "OVR+OpenVR+Compositor_FrameTiming")]
    struct Compositor_FrameTiming {
        fields {
            pub m_nSize: u32,
            pub m_nFrameIndex: u32,
            pub m_nNumFramePresents: u32,
            pub m_nNumMisPresented: u32,
            pub m_nNumDroppedFrames: u32,
            pub m_nReprojectionFlags: u32,
            pub m_flSystemTimeInSeconds: f64,
            pub m_flPreSubmitGpuMs: f32,
            pub m_flPostSubmitGpuMs: f32,
            pub m_flTotalRenderGpuMs: f32,
            pub m_flCompositorRenderGpuMs: f32,
            pub m_flCompositorRenderCpuMs: f32,
            pub m_flCompositorIdleCpuMs: f32,
            pub m_flClientFrameIntervalMs: f32,
            pub m_flPresentCallCpuMs: f32,
            pub m_flWaitForPresentCpuMs: f32,
            pub m_flSubmitFrameMs: f32,
            pub m_flWaitGetPosesCalledMs: f32,
            pub m_flNewPosesReadyMs: f32,
            pub m_flNewFrameReadyMs: f32,
            pub m_flCompositorUpdateStartMs: f32,
            pub m_flCompositorUpdateEndMs: f32,
            pub m_flCompositorRenderStartMs: f32,
            pub m_HmdPose: crate::OVR::OpenVR::TrackedDevicePose_t,
        }
    }
}
