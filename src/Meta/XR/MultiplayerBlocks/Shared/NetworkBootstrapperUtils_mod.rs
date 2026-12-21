use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Shared+NetworkBootstrapperUtils")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Shared", "NetworkBootstrapperUtils", feature = "Meta+XR+MultiplayerBlocks+Shared+NetworkBootstrapperUtils")]
    class NetworkBootstrapperUtils: __il::Il2CppObject {
        methods {
            static fn OnColocationFailed(e: crate::Meta::XR::MultiplayerBlocks::Colocation::ColocationFailedReason);
            static fn SetEntitlementIds(info: crate::Meta::XR::MultiplayerBlocks::Shared::PlatformInfo, param: __il::ByRefMut<crate::Meta::XR::MultiplayerBlocks::Shared::NetworkBootstrapperParams>);
            static fn SetUpAndStartAutomaticColocation(param: __il::ByRefMut<crate::Meta::XR::MultiplayerBlocks::Shared::NetworkBootstrapperParams>, anchorPrefab: __il::Gc<crate::UnityEngine::GameObject>, networkData: __il::Gc<crate::Meta::XR::MultiplayerBlocks::Colocation::INetworkData>, networkMessenger: __il::Gc<crate::Meta::XR::MultiplayerBlocks::Colocation::INetworkMessenger>);
        }
    }
}
