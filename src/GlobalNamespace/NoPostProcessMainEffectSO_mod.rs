use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoPostProcessMainEffectSO")]
cordl_type! {
    #[il2cpp("", "NoPostProcessMainEffectSO", feature = "NoPostProcessMainEffectSO")]
    class NoPostProcessMainEffectSO: crate::GlobalNamespace::MainEffectSO, marker = UnityObject {
        fields {
            pub _fadeShader: __il::Gc<crate::UnityEngine::Shader>,
            pub _setAlphaShader: __il::Gc<crate::UnityEngine::Shader>,
            pub _baseColorBoost: f32,
            pub _baseColorBoostThreshold: f32,
            pub _fadeMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _setAlphaMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub clearScreenAlpha: bool,
            pub _propertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>,
            pub _triangleMesh: __il::Gc<crate::UnityEngine::Mesh>,
        }
        methods {
            static fn CreateFullScreenTriangleVertexPosition(z: f32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>;
            inst fn InitTriangleMeshIfNeeded();
            ctor fn New();
            inst fn OnDisable();
            virtual(4) fn OnEnable();
            virtual(8) fn PostRender(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, fade: f32);
            virtual(6) fn PreRender(cmd: __il::Gc<crate::UnityEngine::Rendering::IBaseCommandBuffer>);
            inst fn _ctor() = ".ctor";
            virtual(9) fn get_hasPostProcessEffect() -> bool;
        }
    }
}
