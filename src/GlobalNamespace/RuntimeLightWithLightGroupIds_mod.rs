use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RuntimeLightWithLightGroupIds")]
cordl_type! {
    #[il2cpp("", "RuntimeLightWithLightGroupIds", feature = "RuntimeLightWithLightGroupIds")]
    class RuntimeLightWithLightGroupIds: crate::GlobalNamespace::LightWithIds, contract = RuntimeLightWithLightGroupIds_Methods, marker = UnityObject {
        fields {
            pub _lightGroupList: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LightGroup>>>,
            pub _intensity: f32,
            pub _maxIntensity: f32,
            pub _multiplyColorByAlpha: bool,
            pub _lightIntensityData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::RuntimeLightWithLightGroupIds_LightIntensitiesWithId>>>,
        }
        types {
            #[cfg(feature = "RuntimeLightWithLightGroupIds+LightIntensitiesWithId")]
            pub LightIntensitiesWithId = crate::GlobalNamespace::RuntimeLightWithLightGroupIds_LightIntensitiesWithId;
        }
        methods {
            virtual(4) fn Awake();
            abstract(8) fn ColorWasSet(color: crate::UnityEngine::Color);
            virtual(6) fn GetLightWithIds() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::LightWithIds_LightWithId>>>;
            ctor fn New();
            inst fn ProcessColor(color: crate::UnityEngine::Color, intensity: f32) -> crate::UnityEngine::Color;
            virtual(7) fn ProcessNewColorData();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_RuntimeLightWithLightGroupIds+LightIntensitiesWithId")]
cordl_type! {
    #[il2cpp("", "RuntimeLightWithLightGroupIds/LightIntensitiesWithId", feature = "RuntimeLightWithLightGroupIds+LightIntensitiesWithId")]
    class RuntimeLightWithLightGroupIds_LightIntensitiesWithId: crate::GlobalNamespace::LightWithIds_LightWithId {
        fields {
            pub _intensity: f32,
        }
        methods {
            ctor fn New(lightId: i32, intensity: f32);
            inst fn _ctor(lightId: i32, intensity: f32) = ".ctor";
            inst fn get_intensity() -> f32;
            inst fn set_intensity(value: f32);
        }
    }
}
