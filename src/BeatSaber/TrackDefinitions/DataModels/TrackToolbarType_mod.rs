use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+TrackDefinitions+DataModels+TrackToolbarType")]
cordl_type! {
    #[il2cpp("BeatSaber.TrackDefinitions.DataModels", "TrackToolbarType")]
    enum TrackToolbarType: i32 {
        BtsCharacterSelection = 5i32,
        CarSelection = 6i32,
        FloatValue = 3i32,
        IntValue = 4i32,
        Lights = 0i32,
        None = -1i32,
        Toggle = 1i32,
    }
}
