use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightmapLightsWithIds")]
cordl_type! {
    #[il2cpp("", "LightmapLightsWithIds", feature = "LightmapLightsWithIds")]
    class LightmapLightsWithIds: crate::GlobalNamespace::LightWithIds, fields_at = 0x34, marker = UnityObject {
        fields {
            pub _maxTotalIntensity: f32,
            pub _lightIntensityData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LightmapLightsWithIds_LightIntensitiesWithId>>>,
        }
        types {
            #[cfg(feature = "LightmapLightsWithIds+LightIntensitiesWithId")]
            pub LightIntensitiesWithId = crate::GlobalNamespace::LightmapLightsWithIds_LightIntensitiesWithId;
        }
        methods {
            virtual(6) fn GetLightWithIds() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::LightWithIds_LightWithId>>>;
            ctor fn New();
            virtual(7) fn ProcessNewColorData();
            inst fn _ctor() = ".ctor";
            inst fn get_maxTotalIntensity() -> f32;
            inst fn set_maxTotalIntensity(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_LightmapLightsWithIds+LightIntensitiesWithId")]
cordl_type! {
    #[il2cpp("", "LightmapLightsWithIds/LightIntensitiesWithId", feature = "LightmapLightsWithIds+LightIntensitiesWithId")]
    class LightmapLightsWithIds_LightIntensitiesWithId: crate::GlobalNamespace::LightWithIds_LightWithId {
        fields {
            pub _bakeId: crate::GlobalNamespace::LightConstants_BakeId,
            pub _intensity: f32,
            pub _weight: f32,
            pub _lightmapLightIdColorPropertyId: i32,
            pub _lightProbeLightIdColorPropertyId: i32,
            pub _initializedPropertyIds: bool,
        }
        methods {
            ctor fn New();
            inst fn SetDataToShaders(lightmapColor: crate::UnityEngine::Color, probeColor: crate::UnityEngine::Color);
            inst fn _ctor() = ".ctor";
            inst fn get_bakeId() -> crate::GlobalNamespace::LightConstants_BakeId;
            inst fn get_intensity() -> f32;
            inst fn get_weight() -> f32;
            inst fn set_intensity(value: f32);
            inst fn set_weight(value: f32);
        }
    }
}
