use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Colocation+NetworkDataUtils")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Colocation", "NetworkDataUtils", feature = "Meta+XR+MultiplayerBlocks+Colocation+NetworkDataUtils")]
    class NetworkDataUtils: __il::Il2CppObject {
        methods {
            static fn GetAllPlayersColocatedWith(oculusId: u64, includeMyself: bool) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Meta::XR::MultiplayerBlocks::Colocation::Player>>;
            static fn GetAllPlayersFromColocationGroupId(colocationGroupId: u32) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Meta::XR::MultiplayerBlocks::Colocation::Player>>;
            static fn GetOculusIdOfColocatedGroupOwnerFromColocationGroupId(colocationGroupId: u32) -> crate::System::Nullable_1<u64>;
            static fn GetPlayerFromOculusId(oculusId: u64) -> crate::System::Nullable_1<crate::Meta::XR::MultiplayerBlocks::Colocation::Player>;
        }
    }
}
