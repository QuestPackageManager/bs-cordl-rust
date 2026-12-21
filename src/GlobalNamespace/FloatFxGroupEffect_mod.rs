use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatFxGroupEffect")]
cordl_type! {
    #[il2cpp("", "FloatFxGroupEffect", feature = "FloatFxGroupEffect")]
    class FloatFxGroupEffect: __il::Il2CppObject {
        fields {
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _handler: __il::Gc<crate::GlobalNamespace::FloatFxEventHandler>,
            pub _floatFxBeatmapEventCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
        }
        types {
            #[cfg(feature = "FloatFxGroupEffect+InitData")]
            pub InitData = crate::GlobalNamespace::FloatFxGroupEffect_InitData;
        }
        methods {
            inst fn Cleanup();
            ctor fn New(initData: __il::Gc<crate::GlobalNamespace::FloatFxGroupEffect_InitData>, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>);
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
