use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlatformEnvironment")]
cordl_type! {
    #[il2cpp("", "PlatformEnvironment")]
    enum PlatformEnvironment: u8 {
        Certification = 1u8,
        Development = 0u8,
        Production = 2u8,
    }
}
