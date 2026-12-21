use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+GlobalIllumination+FalloffType")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.GlobalIllumination", "FalloffType")]
    enum FalloffType: u8 {
        InverseSquared = 0u8,
        InverseSquaredNoRangeAttenuation = 1u8,
        Legacy = 3u8,
        Linear = 2u8,
        Undefined = 4u8,
    }
}
