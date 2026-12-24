use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainMenuMissionInstaller")]
cordl_type! {
    #[il2cpp("", "MainMenuMissionInstaller", feature = "MainMenuMissionInstaller")]
    class MainMenuMissionInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _missionNodesManager: __il::Gc<crate::GlobalNamespace::MissionNodesManager>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
