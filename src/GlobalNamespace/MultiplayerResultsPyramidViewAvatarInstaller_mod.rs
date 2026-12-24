use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerResultsPyramidViewAvatarInstaller")]
cordl_type! {
    #[il2cpp("", "MultiplayerResultsPyramidViewAvatarInstaller", feature = "MultiplayerResultsPyramidViewAvatarInstaller")]
    class MultiplayerResultsPyramidViewAvatarInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
