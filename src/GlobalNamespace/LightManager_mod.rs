use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightManager")]
cordl_type! {
    #[il2cpp("", "LightManager", feature = "LightManager")]
    class LightManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _directionalLightDirections: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub _directionalLightColors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub _directionalLightPositions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub _directionalLightRadii: __il::Gc<__il::Il2CppArray<f32>>,
            pub _pointLightPositions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub _pointLightColors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub lastRefreshFrameNum: i32,
        }
        methods {
            ctor fn New();
            inst fn OnCameraPreRender(context: crate::UnityEngine::Rendering::ScriptableRenderContext, currentCamera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn ResetColors();
            inst fn _ctor() = ".ctor";
        }
    }
}
