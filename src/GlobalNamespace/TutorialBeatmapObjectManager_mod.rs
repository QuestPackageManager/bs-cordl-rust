use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TutorialBeatmapObjectManager")]
cordl_type! {
    #[il2cpp("", "TutorialBeatmapObjectManager", feature = "TutorialBeatmapObjectManager")]
    class TutorialBeatmapObjectManager: crate::GlobalNamespace::BeatmapObjectManager {
        fields {
            pub _tutorialNotePoolContainer: __il::Gc<crate::GlobalNamespace::MemoryPoolContainer_1<__il::Gc<crate::GlobalNamespace::TutorialNoteController>>>,
            pub _bombNotePoolContainer: __il::Gc<crate::GlobalNamespace::MemoryPoolContainer_1<__il::Gc<crate::GlobalNamespace::BombNoteController>>>,
            pub _obstaclePoolContainer: __il::Gc<crate::GlobalNamespace::MemoryPoolContainer_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>,
            pub _initData: __il::Gc<crate::GlobalNamespace::TutorialBeatmapObjectManager_InitData>,
            pub _variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::VariableMovementDataProvider>,
            pub _random: __il::Gc<crate::GlobalNamespace::IRandom>,
        }
        types {
            #[cfg(feature = "TutorialBeatmapObjectManager+InitData")]
            pub InitData = crate::GlobalNamespace::TutorialBeatmapObjectManager_InitData;
        }
        methods {
            virtual(19) fn DespawnInternal_NoteController0(noteController: __il::Gc<crate::GlobalNamespace::NoteController>) = "DespawnInternal";
            virtual(20) fn DespawnInternal_ObstacleController1(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleController>) = "DespawnInternal";
            virtual(21) fn DespawnInternal_SliderController2(sliderNoteController: __il::Gc<crate::GlobalNamespace::SliderController>) = "DespawnInternal";
            ctor fn New(initData: __il::Gc<crate::GlobalNamespace::TutorialBeatmapObjectManager_InitData>, random: __il::Gc<crate::GlobalNamespace::IRandom>, variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::VariableMovementDataProvider>, tutorialNotePool: __il::Gc<crate::GlobalNamespace::TutorialNoteController_Pool>, bombNotePool: __il::Gc<crate::GlobalNamespace::BombNoteController_Pool>, obstaclePool: __il::Gc<crate::GlobalNamespace::ObstacleController_Pool>);
            virtual(17) fn ProcessNoteData(noteData: __il::Gc<crate::GlobalNamespace::NoteData>, noteSpawnData: __il::ByRef<crate::GlobalNamespace::NoteSpawnData>, forceIsFirstNoteBehaviour: bool);
            virtual(16) fn ProcessObstacleData(obstacleData: __il::Gc<crate::GlobalNamespace::ObstacleData>, obstacleSpawnData: __il::ByRef<crate::GlobalNamespace::ObstacleSpawnData>);
            virtual(18) fn ProcessSliderData(sliderData: __il::Gc<crate::GlobalNamespace::SliderData>, sliderSpawnData: __il::ByRef<crate::GlobalNamespace::SliderSpawnData>);
            inst fn _ctor(initData: __il::Gc<crate::GlobalNamespace::TutorialBeatmapObjectManager_InitData>, random: __il::Gc<crate::GlobalNamespace::IRandom>, variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::VariableMovementDataProvider>, tutorialNotePool: __il::Gc<crate::GlobalNamespace::TutorialNoteController_Pool>, bombNotePool: __il::Gc<crate::GlobalNamespace::BombNoteController_Pool>, obstaclePool: __il::Gc<crate::GlobalNamespace::ObstacleController_Pool>) = ".ctor";
            virtual(15) fn get_activeObstacleControllers() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>;
        }
    }
}
#[cfg(feature = "cordl_class_TutorialBeatmapObjectManager+InitData")]
cordl_type! {
    #[il2cpp("", "TutorialBeatmapObjectManager/InitData", feature = "TutorialBeatmapObjectManager+InitData")]
    class TutorialBeatmapObjectManager_InitData: __il::Il2CppObject {
        fields {
            pub cutAngleTolerance: f32,
        }
        methods {
            ctor fn New(cutAngleTolerance: f32);
            inst fn _ctor(cutAngleTolerance: f32) = ".ctor";
        }
    }
}
