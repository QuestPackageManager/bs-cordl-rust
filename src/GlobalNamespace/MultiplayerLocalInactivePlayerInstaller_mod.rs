use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLocalInactivePlayerInstaller")]
cordl_type! {
    #[il2cpp("", "MultiplayerLocalInactivePlayerInstaller", feature = "MultiplayerLocalInactivePlayerInstaller")]
    class MultiplayerLocalInactivePlayerInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _audioManager: __il::Gc<crate::GlobalNamespace::AudioManager>,
            pub _sceneSetupData: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _optionalAvatarDataSender: __il::Gc<crate::BeatSaber::AvatarCore::OptionalAvatarDataSender>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
