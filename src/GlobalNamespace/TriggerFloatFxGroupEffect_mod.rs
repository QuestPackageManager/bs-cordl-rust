use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TriggerFloatFxGroupEffect")]
cordl_type! {
    #[il2cpp("", "TriggerFloatFxGroupEffect", feature = "TriggerFloatFxGroupEffect")]
    class TriggerFloatFxGroupEffect: __il::Il2CppObject {
        fields {
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _floatFxBeatmapEventCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
            pub _initData: __il::Gc<crate::GlobalNamespace::TriggerFloatFxGroupEffect_InitData>,
        }
        types {
            #[cfg(feature = "TriggerFloatFxGroupEffect+InitData")]
            pub InitData = crate::GlobalNamespace::TriggerFloatFxGroupEffect_InitData;
        }
        methods {
            inst fn Cleanup();
            inst fn HandleFloatFxBeatmapEventCallback(currentEvent: __il::Gc<crate::GlobalNamespace::FloatFxBeatmapEventData>);
            ctor fn New(initData: __il::Gc<crate::GlobalNamespace::TriggerFloatFxGroupEffect_InitData>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>);
            inst fn _ctor(initData: __il::Gc<crate::GlobalNamespace::TriggerFloatFxGroupEffect_InitData>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TriggerFloatFxGroupEffect+InitData")]
cordl_type! {
    #[il2cpp("", "TriggerFloatFxGroupEffect/InitData", feature = "TriggerFloatFxGroupEffect+InitData")]
    class TriggerFloatFxGroupEffect_InitData: __il::Il2CppObject {
        fields {
            pub groupId: i32,
            pub elementId: i32,
            pub target: __il::Gc<crate::GlobalNamespace::FloatFxGroupEffectTarget>,
        }
        methods {
            ctor fn New(groupId: i32, elementId: i32, target: __il::Gc<crate::GlobalNamespace::FloatFxGroupEffectTarget>);
            inst fn _ctor(groupId: i32, elementId: i32, target: __il::Gc<crate::GlobalNamespace::FloatFxGroupEffectTarget>) = ".ctor";
        }
    }
}
