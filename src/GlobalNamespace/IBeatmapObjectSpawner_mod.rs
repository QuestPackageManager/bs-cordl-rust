use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IBeatmapObjectSpawner")]
cordl_type! {
    #[il2cpp("", "IBeatmapObjectSpawner", feature = "IBeatmapObjectSpawner")]
    interface IBeatmapObjectSpawner, contract = IBeatmapObjectSpawner_Methods {
        methods {
            virtual(0) fn ProcessNoteData(noteData: __il::Gc<crate::GlobalNamespace::NoteData>, noteSpawnData: __il::ByRef<crate::GlobalNamespace::NoteSpawnData>, forceIsFirstNoteBehaviour: bool);
            virtual(1) fn ProcessObstacleData(obstacleData: __il::Gc<crate::GlobalNamespace::ObstacleData>, obstacleSpawnData: __il::ByRef<crate::GlobalNamespace::ObstacleSpawnData>);
            virtual(2) fn ProcessSliderData(sliderData: __il::Gc<crate::GlobalNamespace::SliderData>, sliderSpawnData: __il::ByRef<crate::GlobalNamespace::SliderSpawnData>);
        }
    }
}
