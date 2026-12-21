use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+AixStructs+ifconf")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation.AixStructs", "ifconf", feature = "System+Net+NetworkInformation+AixStructs+ifconf")]
    struct ifconf, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<16, u64>,
        }
    }
}
