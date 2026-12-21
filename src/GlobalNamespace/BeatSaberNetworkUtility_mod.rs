use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaberNetworkUtility")]
cordl_type! {
    #[il2cpp("", "BeatSaberNetworkUtility", feature = "BeatSaberNetworkUtility")]
    class BeatSaberNetworkUtility: __il::Il2CppObject {
        methods {
            static fn GetHashedUserId(userId: __il::Gc<__il::Il2CppString>, platform: crate::GlobalNamespace::AuthenticationToken_PlatformType) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
