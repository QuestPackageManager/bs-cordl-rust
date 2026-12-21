use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Interface+AlertLevel")]
cordl_type! {
    #[il2cpp("Mono.Security.Interface", "AlertLevel")]
    enum AlertLevel: u8 {
        Fatal = 2u8,
        Warning = 1u8,
    }
}
