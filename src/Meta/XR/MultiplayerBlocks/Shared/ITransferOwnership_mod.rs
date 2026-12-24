use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Shared+ITransferOwnership")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Shared", "ITransferOwnership", feature = "Meta+XR+MultiplayerBlocks+Shared+ITransferOwnership")]
    interface ITransferOwnership, contract = ITransferOwnership_Methods {
        methods {
            virtual(1) fn HasOwnership() -> bool;
            virtual(0) fn TransferOwnershipToLocalPlayer();
        }
    }
}
