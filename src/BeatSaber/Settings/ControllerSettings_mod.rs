use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Settings+ControllerSettings")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "ControllerSettings", feature = "BeatSaber+Settings+ControllerSettings")]
    struct ControllerSettings {
        fields {
            pub position: crate::Unity::Mathematics::float3,
            pub rotation: crate::Unity::Mathematics::float3,
            pub hapticFeedback: bool,
            pub selectedProfile: crate::BeatSaber::Settings::SelectedProfile,
        }
    }
}
