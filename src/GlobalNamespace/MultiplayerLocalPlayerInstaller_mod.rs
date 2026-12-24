use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLocalPlayerInstaller")]
cordl_type! {
    #[il2cpp("", "MultiplayerLocalPlayerInstaller", feature = "MultiplayerLocalPlayerInstaller")]
    class MultiplayerLocalPlayerInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _levelSceneSetupData: __il::Gc<crate::GlobalNamespace::MultiplayerLevelSceneSetupData>,
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _startState: crate::GlobalNamespace::MultiplayerPlayerStartState,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
