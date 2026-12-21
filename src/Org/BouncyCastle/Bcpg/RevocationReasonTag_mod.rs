use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+RevocationReasonTag")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "RevocationReasonTag")]
    enum RevocationReasonTag: u8 {
        KeyCompromised = 2u8,
        KeyRetired = 3u8,
        KeySuperseded = 1u8,
        NoReason = 0u8,
        UserNoLongerValid = 32u8,
    }
}
