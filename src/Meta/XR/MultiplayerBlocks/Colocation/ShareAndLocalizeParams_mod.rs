use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Colocation+ShareAndLocalizeParams")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Colocation", "ShareAndLocalizeParams", feature = "Meta+XR+MultiplayerBlocks+Colocation+ShareAndLocalizeParams")]
    struct ShareAndLocalizeParams {
        fields {
            pub requestingPlayerId: u64,
            pub requestingPlayerOculusId: u64,
            pub anchorUUID: crate::System::Guid,
            pub anchorFlowSucceeded: bool,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor__cordl_bool1(requestingPlayerId: u64, requestingPlayerOculusId: u64, anchorUUID: crate::System::Guid, anchorFlowSucceeded: bool) = ".ctor";
            inst fn _ctor_u64_u64_Guid0(requestingPlayerId: u64, requestingPlayerOculusId: u64, anchorUUID: crate::System::Guid) = ".ctor";
        }
    }
}
