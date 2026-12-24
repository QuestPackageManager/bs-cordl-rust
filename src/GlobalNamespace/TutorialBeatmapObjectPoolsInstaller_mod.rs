use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TutorialBeatmapObjectPoolsInstaller")]
cordl_type! {
    #[il2cpp("", "TutorialBeatmapObjectPoolsInstaller", feature = "TutorialBeatmapObjectPoolsInstaller")]
    class TutorialBeatmapObjectPoolsInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _basicNotePrefab: __il::Gc<crate::GlobalNamespace::TutorialNoteController>,
            pub _bombNotePrefab: __il::Gc<crate::GlobalNamespace::BombNoteController>,
            pub _obstaclePrefab: __il::Gc<crate::GlobalNamespace::ObstacleController>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
