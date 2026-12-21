use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Destinations+DestinationTarget")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "DestinationTarget")]
    enum DestinationTarget: i32 {
        Credits = 8i32,
        LaunchRecordingTool = 10i32,
        MainMenu = 1i32,
        MissionLevel = 6i32,
        MultiplayerLevel = 5i32,
        RecordingTool = 9i32,
        StandardLevel = 4i32,
        StartupError = 3i32,
        Tutorial = 7i32,
    }
}
