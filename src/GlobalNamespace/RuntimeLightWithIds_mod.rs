use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RuntimeLightWithIds")]
cordl_type! {
    #[il2cpp("", "RuntimeLightWithIds", feature = "RuntimeLightWithIds")]
    class RuntimeLightWithIds: crate::GlobalNamespace::LightWithIds, contract = RuntimeLightWithIds_Methods, marker = UnityObject {
        fields {
            pub _lightIntensityData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::RuntimeLightWithIds_LightIntensitiesWithId>>>,
            pub _intensity: f32,
            pub _maxIntensity: f32,
            pub _multiplyColorByAlpha: bool,
            pub _mixType: crate::GlobalNamespace::ColorMixAndWeightingApproach,
        }
        types {
            #[cfg(feature = "RuntimeLightWithIds+LightIntensitiesWithId")]
            pub LightIntensitiesWithId = crate::GlobalNamespace::RuntimeLightWithIds_LightIntensitiesWithId;
        }
        methods {
            abstract(8) fn ColorWasSet(color: crate::UnityEngine::Color);
            virtual(6) fn GetLightWithIds() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::LightWithIds_LightWithId>>>;
            ctor fn New();
            inst fn ProcessColor(color: crate::UnityEngine::Color, intensity: f32) -> crate::UnityEngine::Color;
            virtual(7) fn ProcessNewColorData();
            inst fn _ctor() = ".ctor";
            inst fn get_mixType() -> crate::GlobalNamespace::ColorMixAndWeightingApproach;
        }
    }
}
#[cfg(feature = "cordl_class_RuntimeLightWithIds+LightIntensitiesWithId")]
cordl_type! {
    #[il2cpp("", "RuntimeLightWithIds/LightIntensitiesWithId", feature = "RuntimeLightWithIds+LightIntensitiesWithId")]
    class RuntimeLightWithIds_LightIntensitiesWithId: crate::GlobalNamespace::LightWithIds_LightWithId {
        fields {
            pub _intensity: f32,
        }
        methods {
            ctor fn New_f32_0(lightId: i32, lightIntensity: f32);
            ctor fn New_i32_i32_f32_1(lightId: i32, groupId: i32, elementId: i32, lightIntensity: f32);
            inst fn _ctor_f32_0(lightId: i32, lightIntensity: f32) = ".ctor";
            inst fn _ctor_i32_i32_f32_1(lightId: i32, groupId: i32, elementId: i32, lightIntensity: f32) = ".ctor";
            inst fn get_intensity() -> f32;
            inst fn set_intensity(value: f32);
        }
    }
}
