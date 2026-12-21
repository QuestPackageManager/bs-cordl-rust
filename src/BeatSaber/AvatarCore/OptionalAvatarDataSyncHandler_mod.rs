use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+OptionalAvatarDataSyncHandler")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "OptionalAvatarDataSyncHandler", feature = "BeatSaber+AvatarCore+OptionalAvatarDataSyncHandler")]
    class OptionalAvatarDataSyncHandler: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub didChangeOptionalAvatarDataEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, crate::BeatSaber::AvatarCore::OptionalAvatarData>>,
            pub _latestOptionalAvatarDataDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, __il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, crate::BeatSaber::AvatarCore::OptionalAvatarData>>>>,
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
        }
        methods {
            inst fn Dispose();
            inst fn HandleOptionalAvatarDataChanged(dataType: u32, data: __il::Gc<crate::GlobalNamespace::ByteArrayNetSerializable>, connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>) -> crate::BeatSaber::AvatarCore::OptionalAvatarData;
            inst fn HandleOptionalAvatarDataPacket(packet: __il::Gc<crate::BeatSaber::AvatarCore::OptionalAvatarDataPacket>, connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            ctor fn New(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>);
            inst fn SendOptionalAvatarData(data: crate::BeatSaber::AvatarCore::OptionalAvatarData);
            inst fn TryGetAllLatestOptionalAvatarData(connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, data: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::Dictionary_2<u32, crate::BeatSaber::AvatarCore::OptionalAvatarData>>>) -> bool;
            inst fn _ctor(multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>) = ".ctor";
            inst fn add_didChangeOptionalAvatarDataEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, crate::BeatSaber::AvatarCore::OptionalAvatarData>>);
            inst fn remove_didChangeOptionalAvatarDataEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, crate::BeatSaber::AvatarCore::OptionalAvatarData>>);
        }
    }
}
