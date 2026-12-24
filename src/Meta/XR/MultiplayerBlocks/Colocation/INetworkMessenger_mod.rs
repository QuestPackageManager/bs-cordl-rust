use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Colocation+INetworkMessenger")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Colocation", "INetworkMessenger", feature = "Meta+XR+MultiplayerBlocks+Colocation+INetworkMessenger")]
    interface INetworkMessenger, contract = INetworkMessenger_Methods {
        methods {
            virtual(6) fn RegisterLocalPlayer(localPlayerId: u64);
            virtual(5) fn SendAnchorShareCompleted(targetPlayerId: u64, shareAndLocalizeParams: crate::Meta::XR::MultiplayerBlocks::Colocation::ShareAndLocalizeParams);
            virtual(4) fn SendAnchorShareRequest(targetPlayerId: u64, shareAndLocalizeParams: crate::Meta::XR::MultiplayerBlocks::Colocation::ShareAndLocalizeParams);
            virtual(2) fn add_AnchorShareRequestCompleted(value: __il::Gc<crate::System::Action_1<crate::Meta::XR::MultiplayerBlocks::Colocation::ShareAndLocalizeParams>>);
            virtual(0) fn add_AnchorShareRequestReceived(value: __il::Gc<crate::System::Action_1<crate::Meta::XR::MultiplayerBlocks::Colocation::ShareAndLocalizeParams>>);
            virtual(3) fn remove_AnchorShareRequestCompleted(value: __il::Gc<crate::System::Action_1<crate::Meta::XR::MultiplayerBlocks::Colocation::ShareAndLocalizeParams>>);
            virtual(1) fn remove_AnchorShareRequestReceived(value: __il::Gc<crate::System::Action_1<crate::Meta::XR::MultiplayerBlocks::Colocation::ShareAndLocalizeParams>>);
        }
    }
}
