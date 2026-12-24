use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LocalLeaderboardsInstaller")]
cordl_type! {
    #[il2cpp("", "LocalLeaderboardsInstaller", feature = "LocalLeaderboardsInstaller")]
    class LocalLeaderboardsInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _localLeaderboardsSettings: __il::Gc<crate::GlobalNamespace::LocalLeaderboardsSettingsSO>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
