use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MirroredBeatmapObjectManager")]
cordl_type! {
    #[il2cpp("", "MirroredBeatmapObjectManager", feature = "MirroredBeatmapObjectManager")]
    class MirroredBeatmapObjectManager: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub _mirroredBasicGameNotePoolContainer: __il::Gc<crate::GlobalNamespace::MemoryPoolContainer_1<__il::Gc<crate::GlobalNamespace::MirroredGameNoteController>>>,
            pub _mirroredBurstSliderHeadGameNotePoolContainer: __il::Gc<crate::GlobalNamespace::MemoryPoolContainer_1<__il::Gc<crate::GlobalNamespace::MirroredGameNoteController>>>,
            pub _mirroredBurstSliderGameNotePoolContainer: __il::Gc<crate::GlobalNamespace::MemoryPoolContainer_1<__il::Gc<crate::GlobalNamespace::MirroredGameNoteController>>>,
            pub _mirroredBombNotePoolContainer: __il::Gc<crate::GlobalNamespace::MemoryPoolContainer_1<__il::Gc<crate::GlobalNamespace::MirroredBombNoteController>>>,
            pub _mirroredObstaclePoolContainer: __il::Gc<crate::GlobalNamespace::MemoryPoolContainer_1<__il::Gc<crate::GlobalNamespace::MirroredObstacleController>>>,
            pub _mirroredSlidersPoolContainer: __il::Gc<crate::GlobalNamespace::MemoryPoolContainer_1<__il::Gc<crate::GlobalNamespace::MirroredSliderController>>>,
            pub _gameNoteControllersToMirroredGameNoteControllers: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::GlobalNamespace::IGameNoteMirrorable>, crate::System::ValueTuple_2<__il::Gc<crate::GlobalNamespace::MirroredGameNoteController>, __il::Gc<crate::GlobalNamespace::MemoryPoolContainer_1<__il::Gc<crate::GlobalNamespace::MirroredGameNoteController>>>>>>,
            pub _bombNoteControllersToMirroredBombNoteControllers: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::GlobalNamespace::INoteMirrorable>, __il::Gc<crate::GlobalNamespace::MirroredBombNoteController>>>,
            pub _obstacleControllersToMirroredObstacleControllers: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::GlobalNamespace::ObstacleController>, __il::Gc<crate::GlobalNamespace::MirroredObstacleController>>>,
            pub _sliderControllersToMirroredSliderControllers: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::GlobalNamespace::SliderController>, __il::Gc<crate::GlobalNamespace::MirroredSliderController>>>,
        }
        methods {
            inst fn Dispose();
            inst fn HandleDidHideAllBeatmapObjects(hide: bool);
            inst fn HandleNoteWasDespawned(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
            inst fn HandleNoteWasSpawned(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
            inst fn HandleObstacleWasDespawned(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleController>);
            inst fn HandleObstacleWasSpawned(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleController>);
            inst fn HandleSliderWasDespawned(sliderController: __il::Gc<crate::GlobalNamespace::SliderController>);
            inst fn HandleSliderWasSpawned(sliderController: __il::Gc<crate::GlobalNamespace::SliderController>);
            inst fn Init(beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>, mirroredBasicGameNotePool: __il::Gc<crate::GlobalNamespace::MirroredGameNoteController_Pool>, burstSliderHeadGameNotePool: __il::Gc<crate::GlobalNamespace::MirroredGameNoteController_Pool>, burstSliderGameNotePool: __il::Gc<crate::GlobalNamespace::MirroredGameNoteController_Pool>, mirroredBombNotePool: __il::Gc<crate::GlobalNamespace::MirroredBombNoteController_Pool>, mirroredObstaclePool: __il::Gc<crate::GlobalNamespace::MirroredObstacleController_Pool>, mirroredSlidersPool: __il::Gc<crate::GlobalNamespace::MirroredSliderController_Pool>);
            ctor fn New();
            inst fn __InvalidateBombNotePool();
            inst fn __InvalidateGameNotePools();
            inst fn _ctor() = ".ctor";
        }
    }
}
