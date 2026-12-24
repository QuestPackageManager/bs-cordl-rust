use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassRenderDataSO")]
cordl_type! {
    #[il2cpp("", "BloomPrePassRenderDataSO", feature = "BloomPrePassRenderDataSO")]
    class BloomPrePassRenderDataSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub data: __il::Gc<crate::GlobalNamespace::BloomPrePassRenderDataSO_Data>,
        }
        types {
            #[cfg(feature = "BloomPrePassRenderDataSO+Data")]
            pub Data = crate::GlobalNamespace::BloomPrePassRenderDataSO_Data;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BloomPrePassRenderDataSO+Data")]
cordl_type! {
    #[il2cpp("", "BloomPrePassRenderDataSO/Data", feature = "BloomPrePassRenderDataSO+Data")]
    class BloomPrePassRenderDataSO_Data: __il::Il2CppObject {
        fields {
            pub bloomPrePassRenderTexture: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub textureToScreenRatio: crate::UnityEngine::Vector2,
            pub viewMatrix: crate::UnityEngine::Matrix4x4,
            pub projectionMatrix: crate::UnityEngine::Matrix4x4,
            pub stereoCameraEyeOffsets: crate::UnityEngine::Vector4,
            pub toneMapping: crate::GlobalNamespace::ToneMapping,
            pub tempTextureHandles: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
