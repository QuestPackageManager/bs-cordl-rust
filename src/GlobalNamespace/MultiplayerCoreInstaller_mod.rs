use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerCoreInstaller")]
cordl_type! {
    #[il2cpp("", "MultiplayerCoreInstaller", feature = "MultiplayerCoreInstaller")]
    class MultiplayerCoreInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _scoreSyncStateManagerPrefab: __il::Gc<crate::GlobalNamespace::ScoreSyncStateManager>,
            pub _multiplayerBadgesModel: __il::Gc<crate::GlobalNamespace::MultiplayerBadgesModelSO>,
            pub _sceneSetupData: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>,
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
