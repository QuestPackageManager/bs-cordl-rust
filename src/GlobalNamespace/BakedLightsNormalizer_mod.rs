use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BakedLightsNormalizer")]
cordl_type! {
    #[il2cpp("", "BakedLightsNormalizer", feature = "BakedLightsNormalizer")]
    class BakedLightsNormalizer: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _maxTotalIntensity: f32,
            pub _lightmapLightDict: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::LightConstants_BakeId, __il::Gc<crate::GlobalNamespace::LightmapLightWithIds>>>,
            pub _lightmapDictInitialized: bool,
            pub _grayscaleTotal: f32,
            pub _lastCalculatedOnFrame: i32,
            pub _grayscaleCalculatedOnce: bool,
            pub _newUpdates: bool,
        }
        consts {
            kMaxFramesWithoutUpdate: i32 = 5i32;
        }
        methods {
            inst fn GetLightmapLights();
            inst fn GetNormalizationMultiplier() -> f32;
            inst fn LateUpdate();
            ctor fn New();
            inst fn UpdateGrayscaleTotal();
            inst fn _ctor() = ".ctor";
            inst fn get_lightmapLightDict() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::LightConstants_BakeId, __il::Gc<crate::GlobalNamespace::LightmapLightWithIds>>>;
            inst fn get_maxTotalIntensity() -> f32;
        }
    }
}
