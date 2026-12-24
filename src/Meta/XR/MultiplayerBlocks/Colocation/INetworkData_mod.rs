use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Colocation+INetworkData")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Colocation", "INetworkData", feature = "Meta+XR+MultiplayerBlocks+Colocation+INetworkData")]
    interface INetworkData, contract = INetworkData_Methods {
        methods {
            virtual(5) fn AddAnchor(anchor: crate::Meta::XR::MultiplayerBlocks::Colocation::Anchor);
            virtual(0) fn AddPlayer(player: crate::Meta::XR::MultiplayerBlocks::Colocation::Player);
            virtual(8) fn GetAllAnchors() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Meta::XR::MultiplayerBlocks::Colocation::Anchor>>;
            virtual(4) fn GetAllPlayers() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Meta::XR::MultiplayerBlocks::Colocation::Player>>;
            virtual(7) fn GetAnchor(ownerOculusId: u64) -> crate::System::Nullable_1<crate::Meta::XR::MultiplayerBlocks::Colocation::Anchor>;
            virtual(9) fn GetColocationGroupCount() -> u32;
            virtual(3) fn GetPlayerWithOculusId(oculusId: u64) -> crate::System::Nullable_1<crate::Meta::XR::MultiplayerBlocks::Colocation::Player>;
            virtual(2) fn GetPlayerWithPlayerId(playerId: u64) -> crate::System::Nullable_1<crate::Meta::XR::MultiplayerBlocks::Colocation::Player>;
            virtual(10) fn IncrementColocationGroupCount();
            virtual(6) fn RemoveAnchor(anchor: crate::Meta::XR::MultiplayerBlocks::Colocation::Anchor);
            virtual(1) fn RemovePlayer(player: crate::Meta::XR::MultiplayerBlocks::Colocation::Player);
        }
    }
}
