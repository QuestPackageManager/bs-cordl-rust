use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapObjectsInstaller")]
cordl_type! {
    #[il2cpp("", "BeatmapObjectsInstaller", feature = "BeatmapObjectsInstaller")]
    class BeatmapObjectsInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _normalBasicNotePrefab: __il::Gc<crate::GlobalNamespace::GameNoteController>,
            pub _proModeNotePrefab: __il::Gc<crate::GlobalNamespace::GameNoteController>,
            pub _burstSliderHeadNotePrefab: __il::Gc<crate::GlobalNamespace::GameNoteController>,
            pub _burstSliderNotePrefab: __il::Gc<crate::GlobalNamespace::BurstSliderGameNoteController>,
            pub _bombNotePrefab: __il::Gc<crate::GlobalNamespace::BombNoteController>,
            pub _obstaclePrefab: __il::Gc<crate::GlobalNamespace::ObstacleController>,
            pub _sliderShortPrefab: __il::Gc<crate::GlobalNamespace::SliderController>,
            pub _sliderMediumPrefab: __il::Gc<crate::GlobalNamespace::SliderController>,
            pub _sliderLongPrefab: __il::Gc<crate::GlobalNamespace::SliderController>,
            pub _beatLinePrefab: __il::Gc<crate::GlobalNamespace::BeatLine>,
            pub _sceneSetupData: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
