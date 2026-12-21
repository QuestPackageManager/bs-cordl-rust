use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerActivePlayersTimeOffsetAverage")]
cordl_type! {
    #[il2cpp("", "MultiplayerActivePlayersTimeOffsetAverage", feature = "MultiplayerActivePlayersTimeOffsetAverage")]
    class MultiplayerActivePlayersTimeOffsetAverage: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IMultiplayerObservable,
        }
        fields {
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _lastReturnedOffsetSyncTime: i64,
            pub _timeOfLastValidReturnedTime: i64,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_isFailed() -> bool;
            inst fn get_offsetSyncTime() -> i64;
        }
    }
}
