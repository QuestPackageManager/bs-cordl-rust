use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+AppOverrideKeys_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "AppOverrideKeys_t", feature = "OVR+OpenVR+AppOverrideKeys_t")]
    struct AppOverrideKeys_t {
        fields {
            pub pchKey: crate::System::IntPtr,
            pub pchValue: crate::System::IntPtr,
        }
    }
}
