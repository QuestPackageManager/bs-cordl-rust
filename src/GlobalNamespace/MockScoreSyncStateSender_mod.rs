use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockScoreSyncStateSender")]
cordl_type! {
    #[il2cpp("", "MockScoreSyncStateSender", feature = "MockScoreSyncStateSender")]
    class MockScoreSyncStateSender: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
        }
        methods {
            inst fn Dispose();
            inst fn HandleScoreSyncStateUpdate(nodePose: __il::Gc<crate::GlobalNamespace::StandardScoreSyncStateNetSerializable>, connectedPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>);
            ctor fn New(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>);
            inst fn SendScore(modifiedScore: i32, multipliedScore: i32, immediateMaxPossibleMultipliedScore: i32, combo: i32, multiplier: i32);
            inst fn _ctor(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>) = ".ctor";
        }
    }
}
