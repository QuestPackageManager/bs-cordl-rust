use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+PlayerLoop+TimeUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "TimeUpdate", feature = "UnityEngine+PlayerLoop+TimeUpdate")]
    struct TimeUpdate, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        types {
            #[cfg(feature = "UnityEngine+PlayerLoop+TimeUpdate+WaitForLastPresentationAndUpdateTime")]
            pub WaitForLastPresentationAndUpdateTime = crate::UnityEngine::PlayerLoop::TimeUpdate_WaitForLastPresentationAndUpdateTime;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+PlayerLoop+TimeUpdate+WaitForLastPresentationAndUpdateTime"
)]
cordl_type! {
    #[il2cpp("UnityEngine.PlayerLoop", "TimeUpdate/WaitForLastPresentationAndUpdateTime", feature = "UnityEngine+PlayerLoop+TimeUpdate+WaitForLastPresentationAndUpdateTime")]
    struct TimeUpdate_WaitForLastPresentationAndUpdateTime, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
