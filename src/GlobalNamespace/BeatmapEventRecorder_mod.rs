use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapEventRecorder")]
cordl_type! {
    #[il2cpp("", "BeatmapEventRecorder", feature = "BeatmapEventRecorder")]
    class BeatmapEventRecorder: __il::Il2CppObject {
        fields {
            pub _samples: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::BeatmapEventRecorder_EventCounts>>,
            pub _currentCounts: crate::GlobalNamespace::BeatmapEventRecorder_EventCounts,
            pub _delayedCounts: crate::GlobalNamespace::BeatmapEventRecorder_EventCounts,
            pub _callbackController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _onBeatmapEventWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
        }
        types {
            #[cfg(feature = "BeatmapEventRecorder+EventCounts")]
            pub EventCounts = crate::GlobalNamespace::BeatmapEventRecorder_EventCounts;
        }
        methods {
            inst fn Begin(callbackController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>);
            inst fn CaptureFrame();
            inst fn ClearCallbacks();
            inst fn Finish() -> __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::BeatmapEventRecorder_EventCounts>>;
            static fn GenerateTableReport(samples: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::BeatmapEventRecorder_EventCounts>>) -> __il::Gc<__il::Il2CppString>;
            inst fn HandleBeatmapEvent(data: __il::Gc<crate::GlobalNamespace::BeatmapEventData>);
            ctor fn New(initialFrameCapacity: i32);
            inst fn SetupCallbacks(callbackController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>);
            inst fn _ctor(initialFrameCapacity: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapEventRecorder+EventCounts")]
cordl_type! {
    #[il2cpp("", "BeatmapEventRecorder/EventCounts", feature = "BeatmapEventRecorder+EventCounts")]
    struct BeatmapEventRecorder_EventCounts {
        fields {
            pub bpm: i32,
            pub jumpSpeed: i32,
            pub basic: i32,
            pub boost: i32,
            pub color: i32,
            pub rotation: i32,
            pub translation: i32,
            pub fx: i32,
        }
    }
}
