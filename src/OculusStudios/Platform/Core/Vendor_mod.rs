use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+Vendor")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "Vendor")]
    enum Vendor: u8 {
        Meta = 2u8,
        Sony = 3u8,
        Unknown = 0u8,
        Valve = 1u8,
    }
}
