use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+MultiplayerGameAvatarInstaller")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "MultiplayerGameAvatarInstaller", feature = "BeatSaber+AvatarCore+MultiplayerGameAvatarInstaller")]
    class MultiplayerGameAvatarInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
