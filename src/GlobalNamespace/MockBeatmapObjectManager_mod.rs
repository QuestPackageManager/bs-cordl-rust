use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockBeatmapObjectManager")]
cordl_type! {
    #[il2cpp("", "MockBeatmapObjectManager", feature = "MockBeatmapObjectManager")]
    class MockBeatmapObjectManager: crate::GlobalNamespace::BeatmapObjectManager {
        methods {
            virtual(19) fn DespawnInternal_NoteController0(noteController: __il::Gc<crate::GlobalNamespace::NoteController>) = "DespawnInternal";
            virtual(20) fn DespawnInternal_ObstacleController1(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleController>) = "DespawnInternal";
            virtual(21) fn DespawnInternal_SliderController2(sliderNoteController: __il::Gc<crate::GlobalNamespace::SliderController>) = "DespawnInternal";
            ctor fn New();
            virtual(17) fn ProcessNoteData(noteData: __il::Gc<crate::GlobalNamespace::NoteData>, noteSpawnData: __il::ByRef<crate::GlobalNamespace::NoteSpawnData>, forceIsFirstNoteBehaviour: bool);
            virtual(16) fn ProcessObstacleData(obstacleData: __il::Gc<crate::GlobalNamespace::ObstacleData>, obstacleSpawnData: __il::ByRef<crate::GlobalNamespace::ObstacleSpawnData>);
            virtual(18) fn ProcessSliderData(sliderData: __il::Gc<crate::GlobalNamespace::SliderData>, sliderSpawnData: __il::ByRef<crate::GlobalNamespace::SliderSpawnData>);
            inst fn _ctor() = ".ctor";
            virtual(15) fn get_activeObstacleControllers() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>;
        }
    }
}
