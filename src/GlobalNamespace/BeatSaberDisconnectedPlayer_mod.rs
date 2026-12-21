use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaberDisconnectedPlayer")]
cordl_type! {
    #[il2cpp("", "BeatSaberDisconnectedPlayer", feature = "BeatSaberDisconnectedPlayer")]
    class BeatSaberDisconnectedPlayer: crate::GlobalNamespace::DisconnectedPlayer {
        implements {
            crate::GlobalNamespace::IBeatSaberConnectedPlayer,
            crate::GlobalNamespace::IConnectedPlayer,
        }
        fields {
            pub _multiplayerAvatarsData_k__BackingField: crate::GlobalNamespace::MultiplayerAvatarsData,
        }
        methods {
            ctor fn New(userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, sortIndex: i32);
            inst fn _ctor(userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, sortIndex: i32) = ".ctor";
            inst fn get_multiplayerAvatarsData() -> crate::GlobalNamespace::MultiplayerAvatarsData;
        }
    }
}
