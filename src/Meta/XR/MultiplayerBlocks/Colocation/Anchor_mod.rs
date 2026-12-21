use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Colocation+Anchor")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Colocation", "Anchor", feature = "Meta+XR+MultiplayerBlocks+Colocation+Anchor")]
    struct Anchor {
        implements {
            crate::System::IEquatable_1<crate::Meta::XR::MultiplayerBlocks::Colocation::Anchor>,
        }
        fields {
            pub isAutomaticAnchor: bool,
            pub isAlignmentAnchor: bool,
            pub ownerOculusId: u64,
            pub colocationGroupId: u32,
            pub automaticAnchorUuid: crate::System::Guid,
        }
        methods {
            inst fn Equals(other: crate::Meta::XR::MultiplayerBlocks::Colocation::Anchor) -> bool;
            inst fn _ctor(isAutomaticAnchor: bool, isAlignmentAnchor: bool, ownerOculusId: u64, colocationGroupId: u32, automaticAnchorUuid: crate::System::Guid) = ".ctor";
        }
    }
}
