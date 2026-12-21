use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerConnectedPlayerBeatmapObjectManager")]
cordl_type! {
    #[il2cpp("", "MultiplayerConnectedPlayerBeatmapObjectManager", feature = "MultiplayerConnectedPlayerBeatmapObjectManager")]
    class MultiplayerConnectedPlayerBeatmapObjectManager: crate::GlobalNamespace::BeatmapObjectManager, fields_at = 0x9c {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _firstBasicNoteTime: crate::System::Nullable_1<f32>,
            pub _gameNotePoolContainer: __il::Gc<crate::GlobalNamespace::MemoryPoolContainer_1<__il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerGameNoteController>>>,
            pub _burstSliderHeadGameNotePoolContainer: __il::Gc<crate::GlobalNamespace::MemoryPoolContainer_1<__il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerGameNoteController>>>,
            pub _burstSliderGameNotePoolContainer: __il::Gc<crate::GlobalNamespace::MemoryPoolContainer_1<__il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerGameNoteController>>>,
            pub _bombNotePoolContainer: __il::Gc<crate::GlobalNamespace::MemoryPoolContainer_1<__il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerBombNoteController>>>,
            pub _obstaclePoolContainer: __il::Gc<crate::GlobalNamespace::MemoryPoolContainer_2<__il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerObstacleController>, __il::Gc<crate::GlobalNamespace::ObstacleController>>>,
            pub _beatmapObjectEventManager: __il::Gc<crate::GlobalNamespace::IConnectedPlayerBeatmapObjectEventManager>,
            pub _initData: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerBeatmapObjectManager_InitData>,
            pub _defaultBeatmapObjectSpawnMovementData: __il::Gc<crate::GlobalNamespace::BeatmapObjectSpawnMovementData>,
        }
        types {
            #[cfg(feature = "MultiplayerConnectedPlayerBeatmapObjectManager+InitData")]
            pub InitData = crate::GlobalNamespace::MultiplayerConnectedPlayerBeatmapObjectManager_InitData;
        }
        methods {
            static fn AreNotesSame(noteController: __il::Gc<crate::GlobalNamespace::NoteController>, noteCutInfo: __il::Gc<crate::GlobalNamespace::NoteCutInfoNetSerializable>) -> bool;
            virtual(19) fn DespawnInternal_NoteController0(noteController: __il::Gc<crate::GlobalNamespace::NoteController>) = "DespawnInternal";
            virtual(20) fn DespawnInternal_ObstacleController1(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleController>) = "DespawnInternal";
            virtual(21) fn DespawnInternal_SliderController2(sliderNoteController: __il::Gc<crate::GlobalNamespace::SliderController>) = "DespawnInternal";
            inst fn Dispose();
            inst fn HandleMultiplayerBeatmapObjectEventManagerBeatmapObjectWasCut(noteCutInfo: __il::Gc<crate::GlobalNamespace::NoteCutInfoNetSerializable>);
            inst fn HandleMultiplayerBeatmapObjectEventManagerBeatmapObjectWasSpawned(noteSpawnInfo: __il::Gc<crate::GlobalNamespace::NoteSpawnInfoNetSerializable>);
            inst fn HandleMultiplayerBeatmapObjectEventManagerObstacleWasSpawned(obstacleSpawnInfo: __il::Gc<crate::GlobalNamespace::ObstacleSpawnInfoNetSerializable>);
            inst fn HandleMultiplayerBeatmapObjectEventManagerSliderWasSpawned(sliderSpawnInfo: __il::Gc<crate::GlobalNamespace::SliderSpawnInfoNetSerializable>);
            ctor fn New(initData: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerBeatmapObjectManager_InitData>, beatmapObjectEventManager: __il::Gc<crate::GlobalNamespace::IConnectedPlayerBeatmapObjectEventManager>, gameNotePool: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerGameNoteController_Pool>, burstSliderHeadGameNotePool: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerGameNoteController_Pool>, burstSliderGameNotePool: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerGameNoteController_Pool>, bombNotePool: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerBombNoteController_Pool>, obstaclePool: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerObstacleController_Pool>, variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::VariableMovementDataProvider>);
            virtual(17) fn ProcessNoteData(noteData: __il::Gc<crate::GlobalNamespace::NoteData>, noteSpawnData: __il::ByRef<crate::GlobalNamespace::NoteSpawnData>, forceIsFirstNoteBehaviour: bool);
            virtual(16) fn ProcessObstacleData(obstacleData: __il::Gc<crate::GlobalNamespace::ObstacleData>, obstacleSpawnData: __il::ByRef<crate::GlobalNamespace::ObstacleSpawnData>);
            virtual(18) fn ProcessSliderData(sliderData: __il::Gc<crate::GlobalNamespace::SliderData>, sliderSpawnData: __il::ByRef<crate::GlobalNamespace::SliderSpawnData>);
            inst fn _ctor(initData: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerBeatmapObjectManager_InitData>, beatmapObjectEventManager: __il::Gc<crate::GlobalNamespace::IConnectedPlayerBeatmapObjectEventManager>, gameNotePool: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerGameNoteController_Pool>, burstSliderHeadGameNotePool: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerGameNoteController_Pool>, burstSliderGameNotePool: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerGameNoteController_Pool>, bombNotePool: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerBombNoteController_Pool>, obstaclePool: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerObstacleController_Pool>, variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::VariableMovementDataProvider>) = ".ctor";
            virtual(15) fn get_activeObstacleControllers() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>;
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerConnectedPlayerBeatmapObjectManager+InitData")]
cordl_type! {
    #[il2cpp("", "MultiplayerConnectedPlayerBeatmapObjectManager/InitData", feature = "MultiplayerConnectedPlayerBeatmapObjectManager+InitData")]
    class MultiplayerConnectedPlayerBeatmapObjectManager_InitData: __il::Il2CppObject {
        fields {
            pub disappearingArrows: bool,
            pub ghostNotes: bool,
            pub notesUniformScale: f32,
            pub noteJumpMovementSpeed: f32,
            pub bpm: f32,
        }
        methods {
            ctor fn New(disappearingArrows: bool, ghostNotes: bool, notesUniformScale: f32, noteJumpMovementSpeed: f32, bpm: f32);
            inst fn _ctor(disappearingArrows: bool, ghostNotes: bool, notesUniformScale: f32, noteJumpMovementSpeed: f32, bpm: f32) = ".ctor";
        }
    }
}
