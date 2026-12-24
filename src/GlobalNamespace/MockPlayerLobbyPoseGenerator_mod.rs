use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockPlayerLobbyPoseGenerator")]
cordl_type! {
    #[il2cpp("", "MockPlayerLobbyPoseGenerator", feature = "MockPlayerLobbyPoseGenerator")]
    class MockPlayerLobbyPoseGenerator: __il::Il2CppObject, contract = MockPlayerLobbyPoseGenerator_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub mockNodePoseSyncStateSender: __il::Gc<crate::GlobalNamespace::MockNodePoseSyncStateSender>,
        }
        methods {
            virtual(5) fn Dispose();
            abstract(6) fn Init();
            ctor fn New(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>);
            abstract(7) fn Tick();
            inst fn _ctor(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>) = ".ctor";
        }
    }
}
