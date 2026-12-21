use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+CVRSettingHelper")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVRSettingHelper", feature = "OVR+OpenVR+CVRSettingHelper")]
    struct CVRSettingHelper {
        fields {
            pub m_pSettings: crate::System::IntPtr,
        }
    }
}
