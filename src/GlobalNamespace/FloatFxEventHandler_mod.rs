use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatFxEventHandler")]
cordl_type! {
    #[il2cpp("", "FloatFxEventHandler", feature = "FloatFxEventHandler")]
    class FloatFxEventHandler: __il::Il2CppObject {
        fields {
            pub _tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>,
            pub _setValue: __il::Gc<crate::System::Action_1<f32>>,
            pub _floatTween: __il::Gc<crate::Tweening::FloatTween>,
        }
        types {
            #[cfg(feature = "FloatFxEventHandler+InitData")]
            pub InitData = crate::GlobalNamespace::FloatFxEventHandler_InitData;
        }
        methods {
            inst fn Cleanup();
            inst fn HandleFloatFxEvent(currentEventData: __il::Gc<crate::GlobalNamespace::FloatFxBeatmapEventData>);
            ctor fn New(initData: __il::Gc<crate::GlobalNamespace::FloatFxEventHandler_InitData>);
            inst fn _ctor(initData: __il::Gc<crate::GlobalNamespace::FloatFxEventHandler_InitData>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_FloatFxEventHandler+InitData")]
cordl_type! {
    #[il2cpp("", "FloatFxEventHandler/InitData", feature = "FloatFxEventHandler+InitData")]
    class FloatFxEventHandler_InitData: __il::Il2CppObject {
        fields {
            pub tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>,
            pub setValue: __il::Gc<crate::System::Action_1<f32>>,
        }
        methods {
            ctor fn New(tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>, setValue: __il::Gc<crate::System::Action_1<f32>>);
            inst fn _ctor(tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>, setValue: __il::Gc<crate::System::Action_1<f32>>) = ".ctor";
        }
    }
}
