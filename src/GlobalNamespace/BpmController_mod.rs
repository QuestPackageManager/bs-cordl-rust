use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BpmController")]
cordl_type! {
    #[il2cpp("", "BpmController", feature = "BpmController")]
    class BpmController: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IBpmController,
            crate::System::IDisposable,
        }
        fields {
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _beatmapDataCallback: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
            pub _currentBpm: f32,
        }
        types {
            #[cfg(feature = "BpmController+InitData")]
            pub InitData = crate::GlobalNamespace::BpmController_InitData;
        }
        methods {
            inst fn Dispose();
            inst fn HandleBpmChangeBeatmapEvent(bpmChangeBeatmapEventData: __il::Gc<crate::GlobalNamespace::BPMChangeBeatmapEventData>);
            ctor fn New(initData: __il::Gc<crate::GlobalNamespace::BpmController_InitData>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>);
            inst fn _ctor(initData: __il::Gc<crate::GlobalNamespace::BpmController_InitData>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>) = ".ctor";
            inst fn get_currentBpm() -> f32;
            inst fn get_oneBeatDuration() -> f32;
        }
    }
}
#[cfg(feature = "cordl_class_BpmController+InitData")]
cordl_type! {
    #[il2cpp("", "BpmController/InitData", feature = "BpmController+InitData")]
    class BpmController_InitData: __il::Il2CppObject {
        fields {
            pub startBpm: f32,
        }
        methods {
            ctor fn New(startBpm: f32);
            inst fn _ctor(startBpm: f32) = ".ctor";
        }
    }
}
