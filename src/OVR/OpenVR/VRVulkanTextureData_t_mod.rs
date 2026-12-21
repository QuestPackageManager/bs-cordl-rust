use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VRVulkanTextureData_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VRVulkanTextureData_t", feature = "OVR+OpenVR+VRVulkanTextureData_t")]
    struct VRVulkanTextureData_t {
        fields {
            pub m_nImage: u64,
            pub m_pDevice: crate::System::IntPtr,
            pub m_pPhysicalDevice: crate::System::IntPtr,
            pub m_pInstance: crate::System::IntPtr,
            pub m_pQueue: crate::System::IntPtr,
            pub m_nQueueFamilyIndex: u32,
            pub m_nWidth: u32,
            pub m_nHeight: u32,
            pub m_nFormat: u32,
            pub m_nSampleCount: u32,
        }
    }
}
