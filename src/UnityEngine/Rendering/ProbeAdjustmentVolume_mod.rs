use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeAdjustmentVolume")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeAdjustmentVolume", feature = "UnityEngine+Rendering+ProbeAdjustmentVolume")]
    class ProbeAdjustmentVolume: crate::UnityEngine::MonoBehaviour {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub shape: crate::UnityEngine::Rendering::ProbeAdjustmentVolume_Shape,
            pub _cordl_size: crate::UnityEngine::Vector3,
            pub radius: f32,
            pub mode: crate::UnityEngine::Rendering::ProbeAdjustmentVolume_Mode,
            pub intensityScale: f32,
            pub overriddenDilationThreshold: f32,
            pub virtualOffsetRotation: crate::UnityEngine::Vector3,
            pub virtualOffsetDistance: f32,
            pub geometryBias: f32,
            pub virtualOffsetThreshold: f32,
            pub rayOriginBias: f32,
            pub skyDirection: crate::UnityEngine::Vector3,
            pub skyShadingDirectionRotation: crate::UnityEngine::Vector3,
            pub directSampleCount: i32,
            pub indirectSampleCount: i32,
            pub sampleCountMultiplier: i32,
            pub maxBounces: i32,
            pub skyOcclusionSampleCount: i32,
            pub skyOcclusionMaxBounces: i32,
            pub renderingLayerMaskOperation: crate::UnityEngine::Rendering::ProbeAdjustmentVolume_RenderingLayerMaskOperation,
            pub renderingLayerMask: u8,
            pub version: crate::UnityEngine::Rendering::ProbeAdjustmentVolume_Version,
            pub invalidateProbes: bool,
            pub overrideDilationThreshold: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+ProbeAdjustmentVolume+Mode")]
            pub Mode = crate::UnityEngine::Rendering::ProbeAdjustmentVolume_Mode;
            #[cfg(feature = "UnityEngine+Rendering+ProbeAdjustmentVolume+RenderingLayerMaskOperation")]
            pub RenderingLayerMaskOperation = crate::UnityEngine::Rendering::ProbeAdjustmentVolume_RenderingLayerMaskOperation;
            #[cfg(feature = "UnityEngine+Rendering+ProbeAdjustmentVolume+Shape")]
            pub Shape = crate::UnityEngine::Rendering::ProbeAdjustmentVolume_Shape;
            #[cfg(feature = "UnityEngine+Rendering+ProbeAdjustmentVolume+Version")]
            pub Version = crate::UnityEngine::Rendering::ProbeAdjustmentVolume_Version;
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn UnityEngine_ISerializationCallbackReceiver_OnAfterDeserialize() = "UnityEngine.ISerializationCallbackReceiver.OnAfterDeserialize";
            inst fn UnityEngine_ISerializationCallbackReceiver_OnBeforeSerialize() = "UnityEngine.ISerializationCallbackReceiver.OnBeforeSerialize";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeAdjustmentVolume+Mode")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeAdjustmentVolume/Mode")]
    enum ProbeAdjustmentVolume_Mode: i32 {
        ApplyVirtualOffset = 2i32,
        IntensityScale = 99i32,
        InvalidateProbes = 0i32,
        OverrideRenderingLayerMask = 6i32,
        OverrideSampleCount = 5i32,
        OverrideSkyDirection = 4i32,
        OverrideValidityThreshold = 1i32,
        OverrideVirtualOffsetSettings = 3i32,
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+ProbeAdjustmentVolume+RenderingLayerMaskOperation"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeAdjustmentVolume/RenderingLayerMaskOperation")]
    enum ProbeAdjustmentVolume_RenderingLayerMaskOperation: i32 {
        Add = 1i32,
        Override = 0i32,
        Remove = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeAdjustmentVolume+Shape")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeAdjustmentVolume/Shape")]
    enum ProbeAdjustmentVolume_Shape: i32 {
        Box = 0i32,
        Sphere = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeAdjustmentVolume+Version")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeAdjustmentVolume/Version")]
    enum ProbeAdjustmentVolume_Version: i32 {
        Count = 2i32,
        Initial = 0i32,
        Mode = 1i32,
    }
}
