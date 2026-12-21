use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLevelNoTransitionInstaller")]
cordl_type! {
    #[il2cpp("", "MultiplayerLevelNoTransitionInstaller", feature = "MultiplayerLevelNoTransitionInstaller")]
    class MultiplayerLevelNoTransitionInstaller: crate::Zenject::NoTransitionInstaller {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
