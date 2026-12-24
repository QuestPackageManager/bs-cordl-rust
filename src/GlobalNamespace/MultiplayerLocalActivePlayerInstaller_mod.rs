use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLocalActivePlayerInstaller")]
cordl_type! {
    #[il2cpp("", "MultiplayerLocalActivePlayerInstaller", feature = "MultiplayerLocalActivePlayerInstaller")]
    class MultiplayerLocalActivePlayerInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _optionalAvatarDataSender: __il::Gc<crate::BeatSaber::AvatarCore::OptionalAvatarDataSender>,
            pub _sceneSetupData: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
