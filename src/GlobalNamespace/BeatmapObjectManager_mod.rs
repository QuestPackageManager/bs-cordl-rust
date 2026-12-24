use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapObjectManager")]
cordl_type! {
    #[il2cpp("", "BeatmapObjectManager", feature = "BeatmapObjectManager")]
    class BeatmapObjectManager: __il::Il2CppObject, contract = BeatmapObjectManager_Methods {
        implements {
            crate::GlobalNamespace::IBeatmapObjectSpawner,
            crate::GlobalNamespace::INoteControllerNoteDidDissolveEvent,
            crate::GlobalNamespace::INoteControllerNoteDidFinishJumpEvent,
            crate::GlobalNamespace::INoteControllerNoteDidStartDissolvingEvent,
            crate::GlobalNamespace::INoteControllerNoteDidStartJumpEvent,
            crate::GlobalNamespace::INoteControllerNoteWasCutEvent,
            crate::GlobalNamespace::INoteControllerNoteWasMissedEvent,
            crate::GlobalNamespace::ISliderDidDissolveEvent,
            crate::GlobalNamespace::ISliderDidFinishJumpEvent,
        }
        fields {
            pub noteWasAddedEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::NoteData>, crate::GlobalNamespace::NoteSpawnData>>,
            pub noteWasSpawnedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteController>>>,
            pub noteWasDespawnedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteController>>>,
            pub noteWasMissedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteController>>>,
            pub noteWasCutEvent: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager_NoteWasCutDelegate>,
            pub noteDidStartJumpEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteController>>>,
            pub noteDidStartDissolvingEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteControllerBase>>>,
            pub obstacleWasAddedEvent: __il::Gc<crate::System::Action_3<__il::Gc<crate::GlobalNamespace::ObstacleData>, crate::GlobalNamespace::ObstacleSpawnData, f32>>,
            pub obstacleWasSpawnedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>,
            pub obstacleWasDespawnedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>,
            pub obstacleDidPassThreeQuartersOfMove2Event: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>,
            pub obstacleDidPassAvoidedMarkEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>,
            pub sliderWasAddedEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::SliderData>, crate::GlobalNamespace::SliderSpawnData>>,
            pub sliderWasSpawnedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::SliderController>>>,
            pub sliderWasDespawnedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::SliderController>>>,
            pub didHideAllBeatmapObjectsEvent: __il::Gc<crate::System::Action_1<bool>>,
            pub _allBeatmapObjects: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::IBeatmapObjectController>>>,
            pub _spawnHidden_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "BeatmapObjectManager+NoteWasCutDelegate")]
            pub NoteWasCutDelegate = crate::GlobalNamespace::BeatmapObjectManager_NoteWasCutDelegate;
        }
        methods {
            inst fn AddSpawnedNoteController(noteController: __il::Gc<crate::GlobalNamespace::NoteController>, noteSpawnData: crate::GlobalNamespace::NoteSpawnData);
            inst fn AddSpawnedObstacleController(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleController>, obstacleSpawnData: crate::GlobalNamespace::ObstacleSpawnData);
            inst fn AddSpawnedSliderController(sliderController: __il::Gc<crate::GlobalNamespace::SliderController>, sliderSpawnData: crate::GlobalNamespace::SliderSpawnData);
            abstract(19) fn DespawnInternal_NoteController0(noteController: __il::Gc<crate::GlobalNamespace::NoteController>) = "DespawnInternal";
            abstract(20) fn DespawnInternal_ObstacleController1(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleController>) = "DespawnInternal";
            abstract(21) fn DespawnInternal_SliderController2(sliderNoteController: __il::Gc<crate::GlobalNamespace::SliderController>) = "DespawnInternal";
            inst fn Despawn_NoteController0(noteController: __il::Gc<crate::GlobalNamespace::NoteController>) = "Despawn";
            inst fn Despawn_ObstacleController1(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleController>) = "Despawn";
            inst fn Despawn_SliderController2(sliderNoteController: __il::Gc<crate::GlobalNamespace::SliderController>) = "Despawn";
            inst fn DissolveAllObjects();
            inst fn HandleNoteControllerNoteDidDissolve(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
            inst fn HandleNoteControllerNoteDidFinishJump(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
            inst fn HandleNoteControllerNoteDidStartDissolving(noteController: __il::Gc<crate::GlobalNamespace::NoteControllerBase>, duration: f32);
            inst fn HandleNoteControllerNoteDidStartJump(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
            inst fn HandleNoteControllerNoteWasCut(noteController: __il::Gc<crate::GlobalNamespace::NoteController>, noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>);
            inst fn HandleNoteControllerNoteWasMissed(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
            inst fn HandleObstacleDidDissolve(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleController>);
            inst fn HandleObstacleFinishedMovement(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleController>);
            inst fn HandleObstaclePassedAvoidedMark(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleController>);
            inst fn HandleObstaclePassedThreeQuartersOfJumpDuration(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleController>);
            inst fn HandleSliderDidDissolve(sliderController: __il::Gc<crate::GlobalNamespace::SliderController>);
            inst fn HandleSliderDidFinishJump(sliderController: __il::Gc<crate::GlobalNamespace::SliderController>);
            inst fn HideAllBeatmapObjects(hide: bool);
            inst fn INoteControllerNoteWasCutEvent_HandleNoteControllerNoteWasCut(noteController: __il::Gc<crate::GlobalNamespace::NoteController>, noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>) = "INoteControllerNoteWasCutEvent.HandleNoteControllerNoteWasCut";
            ctor fn New();
            inst fn PauseAllBeatmapObjects(pause: bool);
            abstract(17) fn ProcessNoteData(noteData: __il::Gc<crate::GlobalNamespace::NoteData>, noteSpawnData: __il::ByRef<crate::GlobalNamespace::NoteSpawnData>, forceIsFirstNoteBehaviour: bool);
            abstract(16) fn ProcessObstacleData(obstacleData: __il::Gc<crate::GlobalNamespace::ObstacleData>, obstacleSpawnData: __il::ByRef<crate::GlobalNamespace::ObstacleSpawnData>);
            abstract(18) fn ProcessSliderData(sliderData: __il::Gc<crate::GlobalNamespace::SliderData>, sliderSpawnData: __il::ByRef<crate::GlobalNamespace::SliderSpawnData>);
            inst fn RemoveNoteControllerEventCallbacks(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
            inst fn RemoveObstacleEventCallbacks(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleController>);
            inst fn RemoveSliderNoteControllerEventCallbacks(sliderNoteController: __il::Gc<crate::GlobalNamespace::SliderController>);
            inst fn SetNoteControllerEventCallbacks(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
            inst fn SetObstacleEventCallbacks(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleController>);
            inst fn SetSliderNoteControllerEventCallbacks(sliderNoteController: __il::Gc<crate::GlobalNamespace::SliderController>);
            inst fn _ctor() = ".ctor";
            inst fn add_didHideAllBeatmapObjectsEvent(value: __il::Gc<crate::System::Action_1<bool>>);
            inst fn add_noteDidStartDissolvingEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteControllerBase>>>);
            inst fn add_noteDidStartJumpEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteController>>>);
            inst fn add_noteWasAddedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::NoteData>, crate::GlobalNamespace::NoteSpawnData>>);
            inst fn add_noteWasCutEvent(value: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager_NoteWasCutDelegate>);
            inst fn add_noteWasDespawnedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteController>>>);
            inst fn add_noteWasMissedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteController>>>);
            inst fn add_noteWasSpawnedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteController>>>);
            inst fn add_obstacleDidPassAvoidedMarkEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>);
            inst fn add_obstacleDidPassThreeQuartersOfMove2Event(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>);
            inst fn add_obstacleWasAddedEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::GlobalNamespace::ObstacleData>, crate::GlobalNamespace::ObstacleSpawnData, f32>>);
            inst fn add_obstacleWasDespawnedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>);
            inst fn add_obstacleWasSpawnedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>);
            inst fn add_sliderWasAddedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::SliderData>, crate::GlobalNamespace::SliderSpawnData>>);
            inst fn add_sliderWasDespawnedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::SliderController>>>);
            inst fn add_sliderWasSpawnedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::SliderController>>>);
            abstract(15) fn get_activeObstacleControllers() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>;
            inst fn get_spawnHidden() -> bool;
            inst fn remove_didHideAllBeatmapObjectsEvent(value: __il::Gc<crate::System::Action_1<bool>>);
            inst fn remove_noteDidStartDissolvingEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteControllerBase>>>);
            inst fn remove_noteDidStartJumpEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteController>>>);
            inst fn remove_noteWasAddedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::NoteData>, crate::GlobalNamespace::NoteSpawnData>>);
            inst fn remove_noteWasCutEvent(value: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager_NoteWasCutDelegate>);
            inst fn remove_noteWasDespawnedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteController>>>);
            inst fn remove_noteWasMissedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteController>>>);
            inst fn remove_noteWasSpawnedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteController>>>);
            inst fn remove_obstacleDidPassAvoidedMarkEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>);
            inst fn remove_obstacleDidPassThreeQuartersOfMove2Event(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>);
            inst fn remove_obstacleWasAddedEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::GlobalNamespace::ObstacleData>, crate::GlobalNamespace::ObstacleSpawnData, f32>>);
            inst fn remove_obstacleWasDespawnedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>);
            inst fn remove_obstacleWasSpawnedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>);
            inst fn remove_sliderWasAddedEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::SliderData>, crate::GlobalNamespace::SliderSpawnData>>);
            inst fn remove_sliderWasDespawnedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::SliderController>>>);
            inst fn remove_sliderWasSpawnedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::SliderController>>>);
            inst fn set_spawnHidden(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapObjectManager+NoteWasCutDelegate")]
cordl_type! {
    #[il2cpp("", "BeatmapObjectManager/NoteWasCutDelegate", feature = "BeatmapObjectManager+NoteWasCutDelegate")]
    class BeatmapObjectManager_NoteWasCutDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(noteController: __il::Gc<crate::GlobalNamespace::NoteController>, noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(noteController: __il::Gc<crate::GlobalNamespace::NoteController>, noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
