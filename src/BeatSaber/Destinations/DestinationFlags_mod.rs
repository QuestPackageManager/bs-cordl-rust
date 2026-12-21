use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Destinations+DestinationFlags")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "DestinationFlags")]
    enum DestinationFlags: i32 {
        LoadMenu = 1i32,
        MockOnlineServices = 64i32,
        None = 0i32,
        RequiresHealthWarning = 2i32,
    }
}
