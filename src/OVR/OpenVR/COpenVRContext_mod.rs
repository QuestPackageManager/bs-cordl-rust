use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+COpenVRContext")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "COpenVRContext", feature = "OVR+OpenVR+COpenVRContext")]
    struct COpenVRContext {
        fields {
            pub m_pVRSystem: crate::System::IntPtr,
            pub m_pVRChaperone: crate::System::IntPtr,
            pub m_pVRChaperoneSetup: crate::System::IntPtr,
            pub m_pVRCompositor: crate::System::IntPtr,
            pub m_pVROverlay: crate::System::IntPtr,
            pub m_pVRResources: crate::System::IntPtr,
            pub m_pVRRenderModels: crate::System::IntPtr,
            pub m_pVRExtendedDisplay: crate::System::IntPtr,
            pub m_pVRSettings: crate::System::IntPtr,
            pub m_pVRApplications: crate::System::IntPtr,
            pub m_pVRTrackedCamera: crate::System::IntPtr,
            pub m_pVRScreenshots: crate::System::IntPtr,
            pub m_pVRDriverManager: crate::System::IntPtr,
            pub m_pVRInput: crate::System::IntPtr,
            pub m_pVRIOBuffer: crate::System::IntPtr,
            pub m_pVRSpatialAnchors: crate::System::IntPtr,
        }
    }
}
