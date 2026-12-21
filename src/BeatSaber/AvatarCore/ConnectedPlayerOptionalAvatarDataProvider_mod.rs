use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+ConnectedPlayerOptionalAvatarDataProvider")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "ConnectedPlayerOptionalAvatarDataProvider", feature = "BeatSaber+AvatarCore+ConnectedPlayerOptionalAvatarDataProvider")]
    class ConnectedPlayerOptionalAvatarDataProvider: __il::Il2CppObject {
        implements {
            crate::BeatSaber::AvatarCore::IOptionalAvatarDataProvider,
            crate::System::IDisposable,
        }
        fields {
            pub dataDidChangeEvent: __il::Gc<crate::System::Action_1<crate::BeatSaber::AvatarCore::OptionalAvatarData>>,
            pub _connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _optionalAvatarDataSyncHandler: __il::Gc<crate::BeatSaber::AvatarCore::OptionalAvatarDataSyncHandler>,
        }
        methods {
            inst fn Dispose();
            inst fn HandleOptionalAvatarDataSyncHandlerDidChangeOptionalAvatarDataSync(connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, optionalAvatarData: crate::BeatSaber::AvatarCore::OptionalAvatarData);
            ctor fn New(connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>, optionalAvatarDataSyncHandler: __il::Gc<crate::BeatSaber::AvatarCore::OptionalAvatarDataSyncHandler>);
            inst fn SetDisplayContext(avatarDisplayContext: crate::BeatSaber::AvatarCore::AvatarDisplayContext);
            inst fn _ctor(connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>, optionalAvatarDataSyncHandler: __il::Gc<crate::BeatSaber::AvatarCore::OptionalAvatarDataSyncHandler>) = ".ctor";
            inst fn add_dataDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::BeatSaber::AvatarCore::OptionalAvatarData>>);
            inst fn get_currentData() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, crate::BeatSaber::AvatarCore::OptionalAvatarData>>;
            inst fn get_playbackDelayMs() -> i64;
            inst fn remove_dataDidChangeEvent(value: __il::Gc<crate::System::Action_1<crate::BeatSaber::AvatarCore::OptionalAvatarData>>);
        }
    }
}
