use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapEventTweenRecorder")]
cordl_type! {
    #[il2cpp("", "BeatmapEventTweenRecorder", feature = "BeatmapEventTweenRecorder")]
    class BeatmapEventTweenRecorder: __il::Il2CppObject {
        fields {
            pub _samples: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::BeatmapEventTweenRecorder_EventTweens>>,
            pub _activeTweens: crate::GlobalNamespace::BeatmapEventTweenRecorder_EventTweens,
            pub _callbackController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _onBeatmapEventWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
        }
        types {
            #[cfg(feature = "BeatmapEventTweenRecorder+EventTweens")]
            pub EventTweens = crate::GlobalNamespace::BeatmapEventTweenRecorder_EventTweens;
        }
        methods {
            inst fn Begin(callbackController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>);
            inst fn CaptureFrame();
            inst fn ClearCallbacks();
            inst fn Finish() -> __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::BeatmapEventTweenRecorder_EventTweens>>;
            static fn GenerateTableReport(samples: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::BeatmapEventTweenRecorder_EventTweens>>) -> __il::Gc<__il::Il2CppString>;
            inst fn HandleBeatmapEvent(data: __il::Gc<crate::GlobalNamespace::BeatmapEventData>);
            ctor fn New(initialFrameCapacity: i32);
            inst fn SetupCallbacks(callbackController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>);
            inst fn _ctor(initialFrameCapacity: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapEventTweenRecorder+EventTweens")]
cordl_type! {
    #[il2cpp("", "BeatmapEventTweenRecorder/EventTweens", feature = "BeatmapEventTweenRecorder+EventTweens")]
    struct BeatmapEventTweenRecorder_EventTweens {
        fields {
            pub color: i32,
            pub rotation: i32,
            pub translation: i32,
            pub fx: i32,
        }
    }
}
