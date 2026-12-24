use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+QualitySettings")]
cordl_type! {
    #[il2cpp("UnityEngine", "QualitySettings", feature = "UnityEngine+QualitySettings")]
    class QualitySettings: crate::UnityEngine::Object, marker = UnityObject {
        methods {
            static fn OnActiveQualityLevelChanged(previousQualityLevel: i32, currentQualityLevel: i32);
            static fn get_INTERNAL_renderPipeline() -> __il::Gc<crate::UnityEngine::ScriptableObject>;
            static fn get_INTERNAL_renderPipeline_Injected() -> crate::System::IntPtr;
            static fn get_activeColorSpace() -> crate::UnityEngine::ColorSpace;
            static fn get_antiAliasing() -> i32;
            static fn get_billboardsFaceCameraPosition() -> bool;
            static fn get_desiredColorSpace() -> crate::UnityEngine::ColorSpace;
            static fn get_enableLODCrossFade() -> bool;
            static fn get_lodBias() -> f32;
            static fn get_maximumLODLevel() -> i32;
            static fn get_meshLodThreshold() -> f32;
            static fn get_renderPipeline() -> __il::Gc<crate::UnityEngine::Rendering::RenderPipelineAsset>;
            static fn get_shadowmaskMode() -> crate::UnityEngine::ShadowmaskMode;
            static fn set_INTERNAL_renderPipeline(value: __il::Gc<crate::UnityEngine::ScriptableObject>);
            static fn set_INTERNAL_renderPipeline_Injected(value: crate::System::IntPtr);
            static fn set_antiAliasing(value: i32);
            static fn set_enableLODCrossFade(value: bool);
            static fn set_maxQueuedFrames(value: i32);
            static fn set_renderPipeline(value: __il::Gc<crate::UnityEngine::Rendering::RenderPipelineAsset>);
            static fn set_vSyncCount(value: i32);
        }
    }
}
