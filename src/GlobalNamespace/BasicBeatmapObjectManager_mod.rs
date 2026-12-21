use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BasicBeatmapObjectManager")]
cordl_type! {
    #[il2cpp("", "BasicBeatmapObjectManager", feature = "BasicBeatmapObjectManager")]
    class BasicBeatmapObjectManager: crate::GlobalNamespace::BeatmapObjectManager {
        fields {
            pub _sliderControllerPool: __il::Gc<crate::GlobalNamespace::SliderController_Pool>,
            pub _variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::VariableMovementDataProvider>,
            pub _initData: __il::Gc<crate::GlobalNamespace::BasicBeatmapObjectManager_InitData>,
            pub _random: __il::Gc<crate::GlobalNamespace::IRandom>,
            pub _determinismConfig: __il::Gc<crate::GlobalNamespace::DeterminismConfig>,
            pub _basicGameNotePoolContainer: __il::Gc<crate::GlobalNamespace::MemoryPoolContainer_1<__il::Gc<crate::GlobalNamespace::GameNoteController>>>,
            pub _burstSliderHeadGameNotePoolContainer: __il::Gc<crate::GlobalNamespace::MemoryPoolContainer_1<__il::Gc<crate::GlobalNamespace::GameNoteController>>>,
            pub _burstSliderGameNotePoolContainer: __il::Gc<crate::GlobalNamespace::MemoryPoolContainer_1<__il::Gc<crate::GlobalNamespace::BurstSliderGameNoteController>>>,
            pub _bombNotePoolContainer: __il::Gc<crate::GlobalNamespace::MemoryPoolContainer_1<__il::Gc<crate::GlobalNamespace::BombNoteController>>>,
            pub _obstaclePoolContainer: __il::Gc<crate::GlobalNamespace::MemoryPoolContainer_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>,
            pub _sliderNotePoolContainersDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::SliderController_LengthType, __il::Gc<crate::GlobalNamespace::MemoryPoolContainer_1<__il::Gc<crate::GlobalNamespace::SliderController>>>>>,
            pub _firstBasicNoteTime: crate::System::Nullable_1<f32>,
        }
        types {
            #[cfg(feature = "BasicBeatmapObjectManager+InitData")]
            pub InitData = crate::GlobalNamespace::BasicBeatmapObjectManager_InitData;
        }
        methods {
            virtual(19) fn DespawnInternal_NoteController1(noteController: __il::Gc<crate::GlobalNamespace::NoteController>) = "DespawnInternal";
            virtual(20) fn DespawnInternal_ObstacleController0(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleController>) = "DespawnInternal";
            virtual(21) fn DespawnInternal_SliderController2(sliderNoteController: __il::Gc<crate::GlobalNamespace::SliderController>) = "DespawnInternal";
            inst fn Init(initData: __il::Gc<crate::GlobalNamespace::BasicBeatmapObjectManager_InitData>, random: __il::Gc<crate::GlobalNamespace::IRandom>, determinismConfig: __il::Gc<crate::GlobalNamespace::DeterminismConfig>, variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::VariableMovementDataProvider>, basicGameNotePool: __il::Gc<crate::GlobalNamespace::GameNoteController_Pool>, burstSliderHeadGameNotePool: __il::Gc<crate::GlobalNamespace::GameNoteController_Pool>, burstSliderGameNotePool: __il::Gc<crate::GlobalNamespace::BurstSliderGameNoteController_Pool>, bombNotePool: __il::Gc<crate::GlobalNamespace::BombNoteController_Pool>, obstaclePool: __il::Gc<crate::GlobalNamespace::ObstacleController_Pool>, sliderPools: __il::Gc<crate::GlobalNamespace::SliderController_Pool>);
            ctor fn New();
            virtual(17) fn ProcessNoteData(noteData: __il::Gc<crate::GlobalNamespace::NoteData>, noteSpawnData: __il::ByRef<crate::GlobalNamespace::NoteSpawnData>, forceIsFirstNoteBehaviour: bool);
            virtual(16) fn ProcessObstacleData(obstacleData: __il::Gc<crate::GlobalNamespace::ObstacleData>, obstacleSpawnData: __il::ByRef<crate::GlobalNamespace::ObstacleSpawnData>);
            virtual(18) fn ProcessSliderData(sliderData: __il::Gc<crate::GlobalNamespace::SliderData>, sliderSpawnData: __il::ByRef<crate::GlobalNamespace::SliderSpawnData>);
            inst fn __InvalidateBombNotePool();
            inst fn __InvalidateGameNotePools();
            inst fn _ctor() = ".ctor";
            virtual(15) fn get_activeObstacleControllers() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>;
        }
    }
}
#[cfg(feature = "cordl_class_BasicBeatmapObjectManager+InitData")]
cordl_type! {
    #[il2cpp("", "BasicBeatmapObjectManager/InitData", feature = "BasicBeatmapObjectManager+InitData")]
    class BasicBeatmapObjectManager_InitData: __il::Il2CppObject {
        fields {
            pub disappearingArrows: bool,
            pub ghostNotes: bool,
            pub cutAngleTolerance: f32,
            pub notesUniformScale: f32,
        }
        methods {
            ctor fn New(disappearingArrows: bool, ghostNotes: bool, cutAngleTolerance: f32, notesUniformScale: f32);
            inst fn _ctor(disappearingArrows: bool, ghostNotes: bool, cutAngleTolerance: f32, notesUniformScale: f32) = ".ctor";
        }
    }
}
