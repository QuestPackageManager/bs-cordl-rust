use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightmapLightWithIdsGroupEntry")]
cordl_type! {
    #[il2cpp("", "LightmapLightWithIdsGroupEntry", feature = "LightmapLightWithIdsGroupEntry")]
    class LightmapLightWithIdsGroupEntry: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _lightmapLightWithIds: __il::Gc<crate::GlobalNamespace::LightmapLightWithIds>,
            pub _groupLightData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LightmapLightWithIdsGroupEntry_GroupLightData>>>,
            pub _individualLightData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LightmapLightWithIdsGroupEntry_LightIntensitiesWithId>>>,
            pub _excludedLightIds: __il::Gc<__il::Il2CppArray<i32>>,
            pub _groupLightsWeighting: crate::GlobalNamespace::ColorMixAndWeightingApproach,
            pub _usesCompositeAddressing: bool,
        }
        types {
            #[cfg(feature = "LightmapLightWithIdsGroupEntry+GroupLightData")]
            pub GroupLightData = crate::GlobalNamespace::LightmapLightWithIdsGroupEntry_GroupLightData;
            #[cfg(feature = "LightmapLightWithIdsGroupEntry+LightIntensitiesWithId")]
            pub LightIntensitiesWithId = crate::GlobalNamespace::LightmapLightWithIdsGroupEntry_LightIntensitiesWithId;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_groupLightData() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LightmapLightWithIdsGroupEntry_GroupLightData>>>;
            inst fn get_groupLightsWeighting() -> crate::GlobalNamespace::ColorMixAndWeightingApproach;
            inst fn get_individualLightData() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LightmapLightWithIdsGroupEntry_LightIntensitiesWithId>>>;
            inst fn get_lightmapLightWithIds() -> __il::Gc<crate::GlobalNamespace::LightmapLightWithIds>;
        }
    }
}
#[cfg(feature = "cordl_class_LightmapLightWithIdsGroupEntry+GroupLightData")]
cordl_type! {
    #[il2cpp("", "LightmapLightWithIdsGroupEntry/GroupLightData", feature = "LightmapLightWithIdsGroupEntry+GroupLightData")]
    class LightmapLightWithIdsGroupEntry_GroupLightData: __il::Il2CppObject {
        fields {
            pub _lightGroup: __il::Gc<crate::GlobalNamespace::LightGroupSO>,
            pub _groupIntensity: f32,
            pub _groupProbeHighlightsIntensityMultiplier: f32,
        }
        methods {
            ctor fn New(lightGroup: __il::Gc<crate::GlobalNamespace::LightGroupSO>, groupIntensity: f32, groupProbeHighlightsIntensityMultiplier: f32);
            inst fn _ctor(lightGroup: __il::Gc<crate::GlobalNamespace::LightGroupSO>, groupIntensity: f32, groupProbeHighlightsIntensityMultiplier: f32) = ".ctor";
            inst fn get_groupIntensity() -> f32;
            inst fn get_groupProbeHighlightsIntensityMultiplier() -> f32;
            inst fn get_lightGroup() -> __il::Gc<crate::GlobalNamespace::LightGroupSO>;
        }
    }
}
#[cfg(feature = "cordl_class_LightmapLightWithIdsGroupEntry+LightIntensitiesWithId")]
cordl_type! {
    #[il2cpp("", "LightmapLightWithIdsGroupEntry/LightIntensitiesWithId", feature = "LightmapLightWithIdsGroupEntry+LightIntensitiesWithId")]
    class LightmapLightWithIdsGroupEntry_LightIntensitiesWithId: __il::Il2CppObject {
        fields {
            pub _lightId: i32,
            pub _intensity: f32,
            pub _probeHighlightsIntensityMultiplier: f32,
        }
        methods {
            ctor fn New(lightId: i32, intensity: f32, probeHighlightsIntensityMultiplier: f32);
            inst fn _ctor(lightId: i32, intensity: f32, probeHighlightsIntensityMultiplier: f32) = ".ctor";
            inst fn get_intensity() -> f32;
            inst fn get_lightId() -> i32;
            inst fn get_probeHighlightsIntensityMultiplier() -> f32;
        }
    }
}
