use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Destinations+DestinationTarget")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "DestinationTarget")]
    enum DestinationTarget: i32 {
        Credits = 7i32,
        LaunchTerminalStartup = 8i32,
        MainMenu = 0i32,
        MissionLevel = 5i32,
        MultiplayerLevel = 4i32,
        StandardLevel = 3i32,
        StartupError = 2i32,
        Tutorial = 6i32,
    }
}
