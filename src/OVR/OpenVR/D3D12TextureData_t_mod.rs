use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+D3D12TextureData_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "D3D12TextureData_t", feature = "OVR+OpenVR+D3D12TextureData_t")]
    struct D3D12TextureData_t {
        fields {
            pub m_pResource: crate::System::IntPtr,
            pub m_pCommandQueue: crate::System::IntPtr,
            pub m_nNodeMask: u32,
        }
    }
}
