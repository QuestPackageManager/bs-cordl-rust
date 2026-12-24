use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolume")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolume", feature = "UnityEngine+Rendering+ProbeVolume")]
    class ProbeVolume: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub version: crate::UnityEngine::Rendering::ProbeVolume_Version,
            pub globalVolume: bool,
            pub mode: crate::UnityEngine::Rendering::ProbeVolume_Mode,
            pub _cordl_size: crate::UnityEngine::Vector3,
            pub overrideRendererFilters: bool,
            pub minRendererVolumeSize: f32,
            pub objectLayerMask: crate::UnityEngine::LayerMask,
            pub lowestSubdivLevelOverride: i32,
            pub highestSubdivLevelOverride: i32,
            pub overridesSubdivLevels: bool,
            pub mightNeedRebaking: bool,
            pub cachedTransform: crate::UnityEngine::Matrix4x4,
            pub cachedHashCode: i32,
            pub fillEmptySpaces: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+ProbeVolume+Mode")]
            pub Mode = crate::UnityEngine::Rendering::ProbeVolume_Mode;
            #[cfg(feature = "UnityEngine+Rendering+ProbeVolume+Version")]
            pub Version = crate::UnityEngine::Rendering::ProbeVolume_Version;
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolume+Mode")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolume/Mode")]
    enum ProbeVolume_Mode: i32 {
        Global = 0i32,
        Local = 2i32,
        Scene = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolume+Version")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolume/Version")]
    enum ProbeVolume_Version: i32 {
        Count = 3i32,
        Initial = 0i32,
        InvertOverrideLevels = 2i32,
        LocalMode = 1i32,
    }
}
