use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LensFlareComponentSRP")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LensFlareComponentSRP", feature = "UnityEngine+Rendering+LensFlareComponentSRP")]
    class LensFlareComponentSRP: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_LensFlareData: __il::Gc<crate::UnityEngine::Rendering::LensFlareDataSRP>,
            pub version: crate::UnityEngine::Rendering::LensFlareComponentSRP_Version,
            pub intensity: f32,
            pub maxAttenuationDistance: f32,
            pub maxAttenuationScale: f32,
            pub distanceAttenuationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub scaleByDistanceCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub attenuationByLightShape: bool,
            pub radialScreenAttenuationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub useOcclusion: bool,
            pub useBackgroundCloudOcclusion: bool,
            pub environmentOcclusion: bool,
            pub useWaterOcclusion: bool,
            pub occlusionRadius: f32,
            pub sampleCount: u32,
            pub occlusionOffset: f32,
            pub scale: f32,
            pub allowOffScreen: bool,
            pub volumetricCloudOcclusion: bool,
            pub occlusionRemapCurve: __il::Gc<crate::UnityEngine::Rendering::TextureCurve>,
            pub lightOverride: __il::Gc<crate::UnityEngine::Light>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+LensFlareComponentSRP+Version")]
            pub Version = crate::UnityEngine::Rendering::LensFlareComponentSRP_Version;
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnValidate();
            inst fn _ctor() = ".ctor";
            inst fn celestialProjectedOcclusionRadius(mainCam: __il::Gc<crate::UnityEngine::Camera>) -> f32;
            inst fn get_lensFlareData() -> __il::Gc<crate::UnityEngine::Rendering::LensFlareDataSRP>;
            inst fn set_lensFlareData(value: __il::Gc<crate::UnityEngine::Rendering::LensFlareDataSRP>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LensFlareComponentSRP+Version")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LensFlareComponentSRP/Version")]
    enum LensFlareComponentSRP_Version: i32 {
        Initial = 0i32,
    }
}
