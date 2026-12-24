use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightmapLightWithIds")]
cordl_type! {
    #[il2cpp("", "LightmapLightWithIds", feature = "LightmapLightWithIds")]
    class LightmapLightWithIds: crate::GlobalNamespace::LightWithIds, fields_at = 0x34, marker = UnityObject {
        fields {
            pub _bakeId: crate::GlobalNamespace::LightConstants_BakeId,
            pub _intensity: f32,
            pub _probeIntensity: f32,
            pub _lightIntensityData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LightmapLightWithIds_LightIntensitiesWithId>>>,
            pub _mixType: crate::GlobalNamespace::ColorMixAndWeightingApproach,
            pub _normalizerWeight: f32,
            pub _bakedLightsNormalizer: __il::Gc<crate::GlobalNamespace::BakedLightsNormalizer>,
            pub _lightmapLightIdColorPropertyId: i32,
            pub _lightProbeLightIdColorPropertyId: i32,
            pub _initializedPropertyIds: bool,
            pub _initializedNormalizer: bool,
            pub _isNormalizerInScene: bool,
            pub _calculatedColorPreNormalization: crate::UnityEngine::Color,
        }
        types {
            #[cfg(feature = "LightmapLightWithIds+LightIntensitiesWithId")]
            pub LightIntensitiesWithId = crate::GlobalNamespace::LightmapLightWithIds_LightIntensitiesWithId;
        }
        methods {
            virtual(4) fn Awake();
            inst fn GetBakedLightsNormalizer();
            virtual(6) fn GetLightWithIds() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::LightWithIds_LightWithId>>>;
            ctor fn New();
            virtual(7) fn ProcessNewColorData();
            inst fn SetChannelColorDirect(channelColor: crate::UnityEngine::Color);
            inst fn SetDataToShaders(lightmapColor: crate::UnityEngine::Color, probeColor: crate::UnityEngine::Color);
            inst fn SetShaderProperties();
            inst fn _ctor() = ".ctor";
            inst fn get_bakeId() -> crate::GlobalNamespace::LightConstants_BakeId;
            inst fn get_calculatedColorPreNormalization() -> crate::UnityEngine::Color;
            inst fn get_intensity() -> f32;
            inst fn get_mixType() -> crate::GlobalNamespace::ColorMixAndWeightingApproach;
            inst fn get_normalizerWeight() -> f32;
            inst fn set_intensity(value: f32);
            inst fn set_normalizerWeight(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_LightmapLightWithIds+LightIntensitiesWithId")]
cordl_type! {
    #[il2cpp("", "LightmapLightWithIds/LightIntensitiesWithId", feature = "LightmapLightWithIds+LightIntensitiesWithId")]
    class LightmapLightWithIds_LightIntensitiesWithId: crate::GlobalNamespace::LightWithIds_LightWithId {
        fields {
            pub _intensity: f32,
            pub _probeHighlightsIntensityMultiplier: f32,
        }
        methods {
            ctor fn New_f32_f32_0(lightId: i32, lightIntensity: f32, probeMultiplier: f32);
            ctor fn New_i32_i32_f32_f32_1(lightId: i32, groupId: i32, elementId: i32, lightIntensity: f32, probeMultiplier: f32);
            inst fn _ctor_f32_f32_0(lightId: i32, lightIntensity: f32, probeMultiplier: f32) = ".ctor";
            inst fn _ctor_i32_i32_f32_f32_1(lightId: i32, groupId: i32, elementId: i32, lightIntensity: f32, probeMultiplier: f32) = ".ctor";
            inst fn get_intensity() -> f32;
            inst fn get_probeHighlightsIntensityMultiplier() -> f32;
        }
    }
}
