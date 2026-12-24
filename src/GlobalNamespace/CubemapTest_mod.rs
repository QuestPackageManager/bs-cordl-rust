use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CubemapTest")]
cordl_type! {
    #[il2cpp("", "CubemapTest", feature = "CubemapTest")]
    class CubemapTest: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _camera: __il::Gc<crate::UnityEngine::Camera>,
            pub _cubemapMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _flatMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _cubemapRenderTexture: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub _downsampledCubemapRenderTexture: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub _cubemapFlatTexture: __il::Gc<crate::UnityEngine::RenderTexture>,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
