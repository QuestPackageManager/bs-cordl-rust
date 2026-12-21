use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DiscoveryPolicy")]
cordl_type! {
    #[il2cpp("", "DiscoveryPolicy")]
    enum DiscoveryPolicy: u8 {
        Hidden = 0u8,
        Public = 2u8,
        WithCode = 1u8,
    }
}
