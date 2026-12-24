use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerObjectInstaller")]
cordl_type! {
    #[il2cpp("", "MultiplayerObjectInstaller", feature = "MultiplayerObjectInstaller")]
    class MultiplayerObjectInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _inEnvironmentTextsPrefab: __il::Gc<crate::GlobalNamespace::MultiplayerScoreRingItem>,
            pub _fireworkItemControllerPrefab: __il::Gc<crate::GlobalNamespace::FireworkItemController>,
            pub _multiplayerResultsPyramidViewAvatarPrefab: __il::Gc<crate::GlobalNamespace::MultiplayerResultsPyramidViewAvatar>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
