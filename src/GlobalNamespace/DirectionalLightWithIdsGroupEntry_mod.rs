use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DirectionalLightWithIdsGroupEntry")]
cordl_type! {
    #[il2cpp("", "DirectionalLightWithIdsGroupEntry", feature = "DirectionalLightWithIdsGroupEntry")]
    class DirectionalLightWithIdsGroupEntry: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _directionalLightWithIds: __il::Gc<crate::GlobalNamespace::DirectionalLightWithIds>,
            pub _groupLightData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::DirectionalLightWithIdsGroupEntry_GroupLightData>>>,
            pub _individualLightData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::DirectionalLightWithIdsGroupEntry_LightIntensitiesWithId>>>,
            pub _excludedLightIds: __il::Gc<__il::Il2CppArray<i32>>,
            pub _groupLightsWeighting: crate::GlobalNamespace::ColorMixAndWeightingApproach,
            pub _usesCompositeAddressing: bool,
        }
        types {
            #[cfg(feature = "DirectionalLightWithIdsGroupEntry+GroupLightData")]
            pub GroupLightData = crate::GlobalNamespace::DirectionalLightWithIdsGroupEntry_GroupLightData;
            #[cfg(feature = "DirectionalLightWithIdsGroupEntry+LightIntensitiesWithId")]
            pub LightIntensitiesWithId = crate::GlobalNamespace::DirectionalLightWithIdsGroupEntry_LightIntensitiesWithId;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_groupLightData() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::DirectionalLightWithIdsGroupEntry_GroupLightData>>>;
            inst fn get_groupLightsWeighting() -> crate::GlobalNamespace::ColorMixAndWeightingApproach;
            inst fn get_individualLightData() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::DirectionalLightWithIdsGroupEntry_LightIntensitiesWithId>>>;
        }
    }
}
#[cfg(feature = "cordl_class_DirectionalLightWithIdsGroupEntry+GroupLightData")]
cordl_type! {
    #[il2cpp("", "DirectionalLightWithIdsGroupEntry/GroupLightData", feature = "DirectionalLightWithIdsGroupEntry+GroupLightData")]
    class DirectionalLightWithIdsGroupEntry_GroupLightData: __il::Il2CppObject {
        fields {
            pub _lightGroup: __il::Gc<crate::GlobalNamespace::LightGroupSO>,
            pub _groupIntensity: f32,
        }
        methods {
            ctor fn New(lightGroup: __il::Gc<crate::GlobalNamespace::LightGroupSO>);
            inst fn _ctor(lightGroup: __il::Gc<crate::GlobalNamespace::LightGroupSO>) = ".ctor";
            inst fn get_groupIntensity() -> f32;
            inst fn get_lightGroup() -> __il::Gc<crate::GlobalNamespace::LightGroupSO>;
        }
    }
}
#[cfg(feature = "cordl_class_DirectionalLightWithIdsGroupEntry+LightIntensitiesWithId")]
cordl_type! {
    #[il2cpp("", "DirectionalLightWithIdsGroupEntry/LightIntensitiesWithId", feature = "DirectionalLightWithIdsGroupEntry+LightIntensitiesWithId")]
    class DirectionalLightWithIdsGroupEntry_LightIntensitiesWithId: __il::Il2CppObject {
        fields {
            pub _lightId: i32,
            pub _intensity: f32,
        }
        methods {
            ctor fn New(lightId: i32, lightIntensity: f32);
            inst fn _ctor(lightId: i32, lightIntensity: f32) = ".ctor";
            inst fn get_intensity() -> f32;
            inst fn get_lightId() -> i32;
        }
    }
}
