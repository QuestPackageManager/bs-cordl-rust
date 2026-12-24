use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_InstancedMaterialLightWithId")]
cordl_type! {
    #[il2cpp("", "InstancedMaterialLightWithId", feature = "InstancedMaterialLightWithId")]
    class InstancedMaterialLightWithId: crate::GlobalNamespace::LightWithIdMonoBehaviour, marker = UnityObject {
        fields {
            pub _materialPropertyBlockColorSetter: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockColorSetter>,
            pub _setColorOnly: bool,
            pub _intensity: f32,
            pub _minAlpha: f32,
            pub _multiplyColorByAlpha: crate::GlobalNamespace::InstancedMaterialLightWithId_MultiplyColorByAlphaType,
            pub _saturateIntensity: bool,
            pub _hdr: bool,
            pub _originalColor: crate::UnityEngine::Color,
            pub _color: crate::UnityEngine::Color,
            pub _startColorWasSet: bool,
        }
        types {
            #[cfg(feature = "InstancedMaterialLightWithId+MultiplyColorByAlphaType")]
            pub MultiplyColorByAlphaType = crate::GlobalNamespace::InstancedMaterialLightWithId_MultiplyColorByAlphaType;
        }
        methods {
            inst fn AddNecessaryComponents();
            virtual(11) fn ColorWasSet(newColor: crate::UnityEngine::Color);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_intensity() -> f32;
            inst fn set_intensity(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_InstancedMaterialLightWithId+MultiplyColorByAlphaType")]
cordl_type! {
    #[il2cpp("", "InstancedMaterialLightWithId/MultiplyColorByAlphaType")]
    enum InstancedMaterialLightWithId_MultiplyColorByAlphaType: i32 {
        AfterApplyingMinAlpha = 2i32,
        BeforeApplyingMinAlpha = 1i32,
        None = 0i32,
    }
}
