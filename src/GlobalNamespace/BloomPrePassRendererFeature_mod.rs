use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassRendererFeature")]
cordl_type! {
    #[il2cpp("", "BloomPrePassRendererFeature", feature = "BloomPrePassRendererFeature")]
    class BloomPrePassRendererFeature: crate::UnityEngine::Rendering::Universal::ScriptableRendererFeature, fields_at = 0x1c, marker = UnityObject {
        fields {
            pub _renderPassEvent: crate::UnityEngine::Rendering::Universal::RenderPassEvent,
            pub _effectOverrideRef: __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceT_1<__il::Gc<crate::GlobalNamespace::BloomPrePassEffectSO>>>,
            pub _iterationHandle: __il::Gc<crate::GlobalNamespace::BloomPrePassRendererFeature_IterationHandle>,
            pub _pass: __il::Gc<crate::GlobalNamespace::BloomPrePassRenderPass>,
            pub _effectOverrideLoadHandle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::GlobalNamespace::BloomPrePassEffectSO>>,
        }
        types {
            #[cfg(feature = "BloomPrePassRendererFeature+IterationHandle")]
            pub IterationHandle = crate::GlobalNamespace::BloomPrePassRendererFeature_IterationHandle;
        }
        methods {
            virtual(9) fn AddRenderPasses(renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            virtual(7) fn Create();
            virtual(11) fn Dispose(disposing: bool);
            inst fn LoadAssetAsync<T>(reference: __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceT_1<T>>, handle: __il::ByRefMut<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<T>>, onLoadFinished: __il::Gc<crate::System::Action_1<T>>);
            ctor fn New();
            inst fn ReleaseHandles();
            static fn ResolveBloomPrePass(camera: __il::Gc<crate::UnityEngine::Camera>) -> __il::Gc<crate::GlobalNamespace::BloomPrePass>;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BloomPrePassRendererFeature+IterationHandle")]
cordl_type! {
    #[il2cpp("", "BloomPrePassRendererFeature/IterationHandle", feature = "BloomPrePassRendererFeature+IterationHandle")]
    class BloomPrePassRendererFeature_IterationHandle: __il::Il2CppObject {
        fields {
            pub guid: crate::System::Guid,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
