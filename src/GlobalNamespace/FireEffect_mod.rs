use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FireEffect")]
cordl_type! {
    #[il2cpp("", "FireEffect", feature = "FireEffect")]
    class FireEffect: crate::UnityEngine::MonoBehaviour, contract = FireEffect_Methods, marker = UnityObject {
        fields {
            pub _groupId: i32,
            pub _elementId: i32,
            pub _lightId: i32,
            pub _flipBookPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
            pub _bloomPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
            pub _useEmissionColor: bool,
            pub _privatePointLightPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
            pub _emissionTextureColorPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
            pub _bloomPrePassRenderer: __il::Gc<crate::GlobalNamespace::BloomPrePassBackgroundNonLightRenderer>,
            pub _bloomIntensityMultiplier: f32,
            pub _pointLightColor: crate::UnityEngine::Color,
            pub _contributeCustomLightColor: bool,
            pub _customLightColorContribution: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _lightWithIdManager: __il::Gc<crate::GlobalNamespace::LightWithIdManager>,
            pub _lightColorBeatmapEventCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
        }
        methods {
            abstract(6) fn HandleColorChangeBeatmapEvent(e: __il::Gc<crate::GlobalNamespace::LightColorBeatmapEventData>);
            ctor fn New();
            inst fn NotifyAlphaWasChanged(currentAlpha: f32);
            virtual(5) fn OnDestroy();
            inst fn SetRenderersEnabled(enabled: bool);
            virtual(4) fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
