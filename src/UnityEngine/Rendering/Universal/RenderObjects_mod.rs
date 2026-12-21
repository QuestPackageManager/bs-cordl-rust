use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+RenderObjects")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "RenderObjects", feature = "UnityEngine+Rendering+Universal+RenderObjects")]
    class RenderObjects: crate::UnityEngine::Rendering::Universal::ScriptableRendererFeature {
        fields {
            pub settings: __il::Gc<crate::UnityEngine::Rendering::Universal::RenderObjects_RenderObjectsSettings>,
            pub renderObjectsPass: __il::Gc<crate::UnityEngine::Rendering::Universal::RenderObjectsPass>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+RenderObjects+CustomCameraSettings")]
            pub CustomCameraSettings = crate::UnityEngine::Rendering::Universal::RenderObjects_CustomCameraSettings;
            #[cfg(feature = "UnityEngine+Rendering+Universal+RenderObjects+FilterSettings")]
            pub FilterSettings = crate::UnityEngine::Rendering::Universal::RenderObjects_FilterSettings;
            #[cfg(feature = "UnityEngine+Rendering+Universal+RenderObjects+RenderObjectsSettings")]
            pub RenderObjectsSettings = crate::UnityEngine::Rendering::Universal::RenderObjects_RenderObjectsSettings;
        }
        methods {
            virtual(7) fn AddRenderPasses(renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            virtual(5) fn Create();
            ctor fn New();
            virtual(9) fn SupportsNativeRenderPass() -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+RenderObjects+CustomCameraSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "RenderObjects/CustomCameraSettings", feature = "UnityEngine+Rendering+Universal+RenderObjects+CustomCameraSettings")]
    class RenderObjects_CustomCameraSettings: __il::Il2CppObject {
        fields {
            pub overrideCamera: bool,
            pub restoreCamera: bool,
            pub offset: crate::UnityEngine::Vector4,
            pub cameraFieldOfView: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+RenderObjects+FilterSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "RenderObjects/FilterSettings", feature = "UnityEngine+Rendering+Universal+RenderObjects+FilterSettings")]
    class RenderObjects_FilterSettings: __il::Il2CppObject {
        fields {
            pub RenderQueueType: crate::UnityEngine::Rendering::Universal::RenderQueueType,
            pub LayerMask: crate::UnityEngine::LayerMask,
            pub PassNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+RenderObjects+RenderObjectsSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "RenderObjects/RenderObjectsSettings", feature = "UnityEngine+Rendering+Universal+RenderObjects+RenderObjectsSettings")]
    class RenderObjects_RenderObjectsSettings: __il::Il2CppObject {
        fields {
            pub passTag: __il::Gc<__il::Il2CppString>,
            pub Event: crate::UnityEngine::Rendering::Universal::RenderPassEvent,
            pub filterSettings: __il::Gc<crate::UnityEngine::Rendering::Universal::RenderObjects_FilterSettings>,
            pub overrideMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub overrideMaterialPassIndex: i32,
            pub overrideShader: __il::Gc<crate::UnityEngine::Shader>,
            pub overrideShaderPassIndex: i32,
            pub overrideMode: crate::UnityEngine::Rendering::Universal::RenderObjects_RenderObjectsSettings_OverrideMaterialMode,
            pub overrideDepthState: bool,
            pub depthCompareFunction: crate::UnityEngine::Rendering::CompareFunction,
            pub enableWrite: bool,
            pub stencilSettings: __il::Gc<crate::UnityEngine::Rendering::Universal::StencilStateData>,
            pub cameraSettings: __il::Gc<crate::UnityEngine::Rendering::Universal::RenderObjects_CustomCameraSettings>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+RenderObjects+RenderObjectsSettings+OverrideMaterialMode")]
            pub OverrideMaterialMode = crate::UnityEngine::Rendering::Universal::RenderObjects_RenderObjectsSettings_OverrideMaterialMode;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+RenderObjects+RenderObjectsSettings+OverrideMaterialMode"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "RenderObjects/RenderObjectsSettings/OverrideMaterialMode")]
    enum RenderObjects_RenderObjectsSettings_OverrideMaterialMode: i32 {
        Material = 1i32,
        None = 0i32,
        Shader = 2i32,
    }
}
