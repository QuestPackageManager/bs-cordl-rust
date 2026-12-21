use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapObjectRecorder")]
cordl_type! {
    #[il2cpp("", "BeatmapObjectRecorder", feature = "BeatmapObjectRecorder")]
    class BeatmapObjectRecorder: __il::Il2CppObject {
        fields {
            pub _samples: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::BeatmapObjectRecorder_ObjectCounts>>,
            pub _objectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub _objectCounts: crate::GlobalNamespace::BeatmapObjectRecorder_ObjectCounts,
        }
        types {
            #[cfg(feature = "BeatmapObjectRecorder+ObjectCounts")]
            pub ObjectCounts = crate::GlobalNamespace::BeatmapObjectRecorder_ObjectCounts;
        }
        methods {
            inst fn Begin(objectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>);
            inst fn CaptureFrame();
            static fn ChangeNoteTypeCount(counts: __il::ByRefMut<crate::GlobalNamespace::BeatmapObjectRecorder_ObjectCounts>, data: __il::Gc<crate::GlobalNamespace::NoteData>, delta: i32) -> bool;
            static fn ChangeSliderTypeCount(counts: __il::ByRefMut<crate::GlobalNamespace::BeatmapObjectRecorder_ObjectCounts>, data: __il::Gc<crate::GlobalNamespace::SliderData>, delta: i32) -> bool;
            inst fn ClearCallbacks();
            inst fn Finish() -> __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::BeatmapObjectRecorder_ObjectCounts>>;
            static fn GenerateTableReport(samples: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::BeatmapObjectRecorder_ObjectCounts>>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(initialFrameCapacity: i32);
            inst fn OnDepawnObstacle(obstacle: __il::Gc<crate::GlobalNamespace::ObstacleController>);
            inst fn OnDespawnNote(note: __il::Gc<crate::GlobalNamespace::NoteController>);
            inst fn OnDespawnSlider(slider: __il::Gc<crate::GlobalNamespace::SliderController>);
            inst fn OnSpawnNote(note: __il::Gc<crate::GlobalNamespace::NoteController>);
            inst fn OnSpawnObstacle(obstacle: __il::Gc<crate::GlobalNamespace::ObstacleController>);
            inst fn OnSpawnSlider(slider: __il::Gc<crate::GlobalNamespace::SliderController>);
            inst fn SetupCallbacks(objectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>);
            inst fn _ctor(initialFrameCapacity: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapObjectRecorder+ObjectCounts")]
cordl_type! {
    #[il2cpp("", "BeatmapObjectRecorder/ObjectCounts", feature = "BeatmapObjectRecorder+ObjectCounts")]
    struct BeatmapObjectRecorder_ObjectCounts {
        fields {
            pub note: i32,
            pub bomb: i32,
            pub burstSliderHead: i32,
            pub burstSliderElement: i32,
            pub slider: i32,
            pub burstSlider: i32,
            pub obstacle: i32,
        }
    }
}
