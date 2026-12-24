use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapObjectSpawnController")]
cordl_type! {
    #[il2cpp("", "BeatmapObjectSpawnController", feature = "BeatmapObjectSpawnController")]
    class BeatmapObjectSpawnController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _beatmapObjectSpawnMovementData: __il::Gc<crate::GlobalNamespace::BeatmapObjectSpawnMovementData>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _beatmapObjectSpawner: __il::Gc<crate::GlobalNamespace::IBeatmapObjectSpawner>,
            pub _jumpOffsetYProvider: __il::Gc<crate::GlobalNamespace::IJumpOffsetYProvider>,
            pub _variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::IVariableMovementDataProvider>,
            pub _beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>,
            pub _initData: __il::Gc<crate::GlobalNamespace::BeatmapObjectSpawnController_InitData>,
            pub didInitEvent: __il::Gc<crate::System::Action>,
            pub _disableSpawning: bool,
            pub _isInitialized: bool,
            pub _obstacleDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
            pub _noteDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
            pub _sliderDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
        }
        types {
            #[cfg(feature = "BeatmapObjectSpawnController+InitData")]
            pub InitData = crate::GlobalNamespace::BeatmapObjectSpawnController_InitData;
        }
        methods {
            inst fn HandleNoteDataCallback(noteData: __il::Gc<crate::GlobalNamespace::NoteData>);
            inst fn HandleObstacleDataCallback(obstacleData: __il::Gc<crate::GlobalNamespace::ObstacleData>);
            inst fn HandleSliderDataCallback(sliderNoteData: __il::Gc<crate::GlobalNamespace::SliderData>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn StopSpawning();
            inst fn _ctor() = ".ctor";
            inst fn add_didInitEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_beatmapObjectSpawnMovementData() -> __il::Gc<crate::GlobalNamespace::BeatmapObjectSpawnMovementData>;
            inst fn get_isInitialized() -> bool;
            inst fn get_noteLinesCount() -> i32;
            inst fn get_noteLinesDistance() -> f32;
            inst fn get_verticalLayerDistance() -> f32;
            inst fn remove_didInitEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapObjectSpawnController+InitData")]
cordl_type! {
    #[il2cpp("", "BeatmapObjectSpawnController/InitData", feature = "BeatmapObjectSpawnController+InitData")]
    class BeatmapObjectSpawnController_InitData: __il::Il2CppObject {
        fields {
            pub beatsPerMinute: f32,
            pub noteLinesCount: i32,
            pub noteJumpMovementSpeed: f32,
            pub noteJumpValueType: crate::GlobalNamespace::BeatmapObjectSpawnMovementData_NoteJumpValueType,
            pub noteJumpValue: f32,
        }
        methods {
            ctor fn New(beatsPerMinute: f32, noteLinesCount: i32, noteJumpMovementSpeed: f32, noteJumpValueType: crate::GlobalNamespace::BeatmapObjectSpawnMovementData_NoteJumpValueType, noteJumpValue: f32);
            inst fn _ctor(beatsPerMinute: f32, noteLinesCount: i32, noteJumpMovementSpeed: f32, noteJumpValueType: crate::GlobalNamespace::BeatmapObjectSpawnMovementData_NoteJumpValueType, noteJumpValue: f32) = ".ctor";
        }
    }
}
