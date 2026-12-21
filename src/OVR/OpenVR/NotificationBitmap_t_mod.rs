use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+NotificationBitmap_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "NotificationBitmap_t", feature = "OVR+OpenVR+NotificationBitmap_t")]
    struct NotificationBitmap_t {
        fields {
            pub m_pImageData: crate::System::IntPtr,
            pub m_nWidth: i32,
            pub m_nHeight: i32,
            pub m_nBytesPerPixel: i32,
        }
    }
}
