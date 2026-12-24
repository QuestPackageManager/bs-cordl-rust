use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BackgroundTextureGradientSwitchEventEffect")]
cordl_type! {
    #[il2cpp("", "BackgroundTextureGradientSwitchEventEffect", feature = "BackgroundTextureGradientSwitchEventEffect")]
    class BackgroundTextureGradientSwitchEventEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _defaultTextureGradient: __il::Gc<crate::GlobalNamespace::BloomPrePassBackgroundTextureGradient>,
            pub _boostTextureGradient: __il::Gc<crate::GlobalNamespace::BloomPrePassBackgroundTextureGradient>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _beatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
        }
        methods {
            inst fn HandleBeatmapEvent(eventData: __il::Gc<crate::GlobalNamespace::ColorBoostBeatmapEventData>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
