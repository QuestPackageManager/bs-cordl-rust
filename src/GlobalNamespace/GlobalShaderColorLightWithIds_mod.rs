use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GlobalShaderColorLightWithIds")]
cordl_type! {
    #[il2cpp("", "GlobalShaderColorLightWithIds", feature = "GlobalShaderColorLightWithIds")]
    class GlobalShaderColorLightWithIds: crate::GlobalNamespace::LightWithIds, marker = UnityObject {
        fields {
            pub _lightIntensityData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::GlobalShaderColorLightWithIds_LightIntensitiesWithId>>>,
            pub _overrideSaturation: bool,
            pub _saturation: f32,
        }
        types {
            #[cfg(feature = "GlobalShaderColorLightWithIds+LightIntensitiesWithId")]
            pub LightIntensitiesWithId = crate::GlobalNamespace::GlobalShaderColorLightWithIds_LightIntensitiesWithId;
        }
        methods {
            virtual(6) fn GetLightWithIds() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::LightWithIds_LightWithId>>>;
            ctor fn New();
            virtual(7) fn ProcessNewColorData();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_GlobalShaderColorLightWithIds+LightIntensitiesWithId")]
cordl_type! {
    #[il2cpp("", "GlobalShaderColorLightWithIds/LightIntensitiesWithId", feature = "GlobalShaderColorLightWithIds+LightIntensitiesWithId")]
    class GlobalShaderColorLightWithIds_LightIntensitiesWithId: crate::GlobalNamespace::LightWithIds_LightWithId {
        fields {
            pub _intensity: f32,
        }
        methods {
            ctor fn New(lightId: i32, lightIntensity: f32);
            inst fn _ctor(lightId: i32, lightIntensity: f32) = ".ctor";
            inst fn get_intensity() -> f32;
            inst fn set_intensity(value: f32);
        }
    }
}
