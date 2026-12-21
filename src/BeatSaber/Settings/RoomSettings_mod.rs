use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Settings+RoomSettings")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "RoomSettings", feature = "BeatSaber+Settings+RoomSettings")]
    struct RoomSettings {
        fields {
            pub center: crate::Unity::Mathematics::float3,
            pub rotation: f32,
        }
    }
}
