use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockPlayerLobbyPoseGeneratorRecording")]
cordl_type! {
    #[il2cpp("", "MockPlayerLobbyPoseGeneratorRecording", feature = "MockPlayerLobbyPoseGeneratorRecording")]
    class MockPlayerLobbyPoseGeneratorRecording: crate::GlobalNamespace::MockPlayerLobbyPoseGenerator {
        methods {
            virtual(6) fn Init();
            ctor fn New(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>);
            virtual(7) fn Tick();
            inst fn _ctor(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>) = ".ctor";
        }
    }
}
