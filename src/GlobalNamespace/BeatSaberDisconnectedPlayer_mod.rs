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
            pub _activeHand_k__BackingField: crate::GlobalNamespace::MultiplayerActiveHand,
            pub _extension_k__BackingField: __il::Gc<crate::GlobalNamespace::ConnectedPlayerExtension>,
        }
        methods {
            ctor fn New(userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, sortIndex: i32);
            inst fn SetMultiplayerAvatarsData(avatarsData: crate::GlobalNamespace::MultiplayerAvatarsData);
            inst fn _ctor(userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, sortIndex: i32) = ".ctor";
            inst fn add_avatarDidChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
            inst fn get_activeHand() -> crate::GlobalNamespace::MultiplayerActiveHand;
            inst fn get_extension() -> __il::Gc<crate::GlobalNamespace::ConnectedPlayerExtension>;
            inst fn get_isAvatarResolved() -> bool;
            inst fn get_multiplayerAvatarsData() -> crate::GlobalNamespace::MultiplayerAvatarsData;
            inst fn remove_avatarDidChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
        }
    }
}
