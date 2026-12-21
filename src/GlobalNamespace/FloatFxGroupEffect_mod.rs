use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatFxGroupEffect")]
cordl_type! {
    #[il2cpp("", "FloatFxGroupEffect", feature = "FloatFxGroupEffect")]
    class FloatFxGroupEffect: __il::Il2CppObject {
        fields {
            pub _tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _floatTween: __il::Gc<crate::Tweening::FloatTween>,
            pub _floatFxBeatmapEventCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
            pub _initData: __il::Gc<crate::GlobalNamespace::FloatFxGroupEffect_InitData>,
        }
        types {
            #[cfg(feature = "FloatFxGroupEffect+InitData")]
            pub InitData = crate::GlobalNamespace::FloatFxGroupEffect_InitData;
        }
        methods {
            inst fn Cleanup();
            inst fn HandleFloatFxBeatmapEventCallback(currentEvent: __il::Gc<crate::GlobalNamespace::FloatFxBeatmapEventData>);
            ctor fn New(initData: __il::Gc<crate::GlobalNamespace::FloatFxGroupEffect_InitData>, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>);
            inst fn SetValue(value: f32);
            inst fn _ctor(initData: __il::Gc<crate::GlobalNamespace::FloatFxGroupEffect_InitData>, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_FloatFxGroupEffect+InitData")]
cordl_type! {
    #[il2cpp("", "FloatFxGroupEffect/InitData", feature = "FloatFxGroupEffect+InitData")]
    class FloatFxGroupEffect_InitData: __il::Il2CppObject {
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
