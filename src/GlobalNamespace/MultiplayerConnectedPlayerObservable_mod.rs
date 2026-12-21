use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerConnectedPlayerObservable")]
cordl_type! {
    #[il2cpp("", "MultiplayerConnectedPlayerObservable", feature = "MultiplayerConnectedPlayerObservable")]
    class MultiplayerConnectedPlayerObservable: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IMultiplayerObservable,
        }
        fields {
            pub _connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
        }
        methods {
            ctor fn New(connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            inst fn _ctor(connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>) = ".ctor";
            inst fn get_isFailed() -> bool;
            inst fn get_offsetSyncTime() -> i64;
        }
    }
}
