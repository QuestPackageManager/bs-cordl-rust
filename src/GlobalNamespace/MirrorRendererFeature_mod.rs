use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MirrorRendererFeature")]
cordl_type! {
    #[il2cpp("", "MirrorRendererFeature", feature = "MirrorRendererFeature")]
    class MirrorRendererFeature: crate::UnityEngine::Rendering::Universal::ScriptableRendererFeature, fields_at = 0x1c, marker = UnityObject {
        fields {
            pub _renderPassEvent: crate::UnityEngine::Rendering::Universal::RenderPassEvent,
            pub _mirrorRendererRef: __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceT_1<__il::Gc<crate::GlobalNamespace::MirrorRendererSO>>>,
            pub _bloomEffectOverrideRef: __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceT_1<__il::Gc<crate::GlobalNamespace::BloomPrePassEffectSO>>>,
            pub _iterationHandle: __il::Gc<crate::GlobalNamespace::MirrorRendererFeature_IterationHandle>,
            pub _mirrorRenderer: __il::Gc<crate::GlobalNamespace::MirrorRendererSO>,
            pub _initializePass: __il::Gc<crate::GlobalNamespace::PlanarMirrorInitializePass>,
            pub _bloomPass: __il::Gc<crate::GlobalNamespace::PlanarMirrorBloomPass>,
            pub _renderPass: __il::Gc<crate::GlobalNamespace::PlanarMirrorRenderPass>,
            pub _bloomEffectOverrideHandle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::GlobalNamespace::BloomPrePassEffectSO>>,
            pub _mirrorRendererHandle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::GlobalNamespace::MirrorRendererSO>>,
            pub _pendingContext: crate::UnityEngine::Rendering::ScriptableRenderContext,
            pub _pendingContextCamera: __il::Gc<crate::UnityEngine::Camera>,
            pub _cullingPlanes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Plane>>,
            pub _eyePlanesLeft: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Plane>>,
            pub _eyePlanesRight: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Plane>>,
        }
        types {
            #[cfg(feature = "MirrorRendererFeature+IterationHandle")]
            pub IterationHandle = crate::GlobalNamespace::MirrorRendererFeature_IterationHandle;
            #[cfg(feature = "MirrorRendererFeature+ShaderStatics")]
            pub ShaderStatics = crate::GlobalNamespace::MirrorRendererFeature_ShaderStatics;
        }
        methods {
            virtual(9) fn AddRenderPasses(renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            virtual(7) fn Create();
            virtual(11) fn Dispose(disposing: bool);
            inst fn HandleBeginCameraRendering(context: crate::UnityEngine::Rendering::ScriptableRenderContext, camera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn HandleEndCameraRendering(context: crate::UnityEngine::Rendering::ScriptableRenderContext, camera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn LoadAssetAsync<T>(reference: __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceT_1<T>>, handle: __il::ByRefMut<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<T>>, onLoadFinished: __il::Gc<crate::System::Action_1<T>>);
            ctor fn New();
            inst fn ReleaseHandles();
            static fn UnionFrustumPlanes(eyeLeft: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Plane>>, eyeRight: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Plane>>, reflectedViewLeft: crate::UnityEngine::Matrix4x4, reflectedViewRight: crate::UnityEngine::Matrix4x4, result: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Plane>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MirrorRendererFeature+IterationHandle")]
cordl_type! {
    #[il2cpp("", "MirrorRendererFeature/IterationHandle", feature = "MirrorRendererFeature+IterationHandle")]
    class MirrorRendererFeature_IterationHandle: __il::Il2CppObject {
        fields {
            pub guid: crate::System::Guid,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MirrorRendererFeature+ShaderStatics")]
cordl_type! {
    #[il2cpp("", "MirrorRendererFeature/ShaderStatics", feature = "MirrorRendererFeature+ShaderStatics")]
    class MirrorRendererFeature_ShaderStatics: __il::Il2CppObject {}
}
