use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Colocation+Player")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Colocation", "Player", feature = "Meta+XR+MultiplayerBlocks+Colocation+Player")]
    struct Player {
        implements {
            crate::System::IEquatable_1<crate::Meta::XR::MultiplayerBlocks::Colocation::Player>,
        }
        fields {
            pub playerId: u64,
            pub oculusId: u64,
            pub colocationGroupId: u32,
        }
        methods {
            inst fn Equals(other: crate::Meta::XR::MultiplayerBlocks::Colocation::Player) -> bool;
            inst fn _ctor(playerId: u64, oculusId: u64, colocationGroupId: u32) = ".ctor";
        }
    }
}
