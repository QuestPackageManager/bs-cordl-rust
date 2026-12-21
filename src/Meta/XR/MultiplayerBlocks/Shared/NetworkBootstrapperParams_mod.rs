use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Shared+NetworkBootstrapperParams")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Shared", "NetworkBootstrapperParams", feature = "Meta+XR+MultiplayerBlocks+Shared+NetworkBootstrapperParams")]
    struct NetworkBootstrapperParams {
        fields {
            pub myPlayerId: u64,
            pub myOculusId: u64,
            pub ovrCameraRig: __il::Gc<crate::GlobalNamespace::OVRCameraRig>,
            pub sharedAnchorManager: __il::Gc<crate::Meta::XR::MultiplayerBlocks::Colocation::SharedAnchorManager>,
            pub colocationLauncher: __il::Gc<crate::Meta::XR::MultiplayerBlocks::Colocation::AutomaticColocationLauncher>,
            pub colocationController: __il::Gc<crate::Meta::XR::MultiplayerBlocks::Shared::ColocationController>,
            pub setupColocationReadyEvents: __il::Gc<crate::System::Action>,
        }
    }
}
