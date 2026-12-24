use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MaterialPropertyBlockPanStutter")]
cordl_type! {
    #[il2cpp("", "MaterialPropertyBlockPanStutter", feature = "MaterialPropertyBlockPanStutter")]
    class MaterialPropertyBlockPanStutter: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _materialPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
            pub _globalSpeedMultiplier: f32,
            pub _playSpeedMultiplier: f32,
            pub _minPlayDurationSec: f32,
            pub _maxPlayDurationSec: f32,
            pub _freezeSpeedMultiplier: f32,
            pub _minFreezeDurationSec: f32,
            pub _maxFreezeDurationSec: f32,
            pub _minJumpSec: f32,
            pub _maxJumpSec: f32,
            pub _shouldUseSharedTimeOffset: bool,
            pub _shouldGlitchLayer1: bool,
            pub _shouldGlitchLayer2: bool,
            pub _shouldGlitchLayer3: bool,
            pub _shouldGlitchDistortion: bool,
            pub _layerCaches: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::MaterialPropertyBlockPanStutter_LayerCache>>,
            pub _activeLayers: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::MaterialPropertyBlockPanStutter_PannedLayer>>,
            pub _isShaderTimeFrozen: bool,
            pub _glitchedTimeOffsetSec: f32,
            pub _unglitchedTimeOffsetSec: f32,
            pub _hasUnglitchedPanning: bool,
            pub _wasUsingSharedTimeOffset: bool,
            pub _lastAppliedGlitchedTimeOffsetSec: f32,
            pub _lastAppliedUnglitchedTimeOffsetSec: f32,
            pub _stateTimeLeftSec: f32,
            pub _isInFreezePhase: bool,
        }
        consts {
            kDistortionPanRatePerSec: f32 = 0.1f32;
            kEmissionPanRatePerSec: f32 = 0.05f32;
            kFreezeShaderTimeKeyword: &'static str = "_CUSTOM_TIME_FREEZE";
            kFullTimePanRatePerSec: f32 = 1f32;
            kLayerCount: i32 = 4i32;
            kMaxTimeOffsetSec: f32 = 600f32;
        }
        types {
            #[cfg(feature = "MaterialPropertyBlockPanStutter+LayerCache")]
            pub LayerCache = crate::GlobalNamespace::MaterialPropertyBlockPanStutter_LayerCache;
            #[cfg(feature = "MaterialPropertyBlockPanStutter+PannedLayer")]
            pub PannedLayer = crate::GlobalNamespace::MaterialPropertyBlockPanStutter_PannedLayer;
        }
        methods {
            inst fn AdvancePhase();
            inst fn ApplyLayerOffsets(materialPropertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>);
            static fn GetFirstSharedMaterial(renderers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Renderer>>>) -> __il::Gc<crate::UnityEngine::Material>;
            inst fn IsLayerGlitchEnabled(index: i32) -> bool;
            ctor fn New();
            inst fn OnEnable();
            inst fn RefreshLayerCaches(shouldWarnIfUnsupported: bool);
            static fn ResolveLayers(material: __il::Gc<crate::UnityEngine::Material>) -> __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::MaterialPropertyBlockPanStutter_PannedLayer>>;
            inst fn SetLayerEnabled(index: i32, isEnabled: bool) -> bool;
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MaterialPropertyBlockPanStutter+LayerCache")]
cordl_type! {
    #[il2cpp("", "MaterialPropertyBlockPanStutter/LayerCache", feature = "MaterialPropertyBlockPanStutter+LayerCache")]
    struct MaterialPropertyBlockPanStutter_LayerCache {
        fields {
            pub baseScaleOffset: crate::UnityEngine::Vector4,
            pub panSpeed: crate::UnityEngine::Vector4,
            pub isEnabled: bool,
        }
    }
}
#[cfg(feature = "cordl_class_MaterialPropertyBlockPanStutter+PannedLayer")]
cordl_type! {
    #[il2cpp("", "MaterialPropertyBlockPanStutter/PannedLayer", feature = "MaterialPropertyBlockPanStutter+PannedLayer")]
    struct MaterialPropertyBlockPanStutter_PannedLayer {
        fields {
            pub scaleOffsetPropertyId: i32,
            pub speedPropertyId: i32,
            pub panRatePerSec: f32,
        }
        methods {
            inst fn _ctor(scaleOffsetPropertyName: __il::Gc<__il::Il2CppString>, speedPropertyName: __il::Gc<__il::Il2CppString>, panRatePerSec: f32) = ".ctor";
        }
    }
}
