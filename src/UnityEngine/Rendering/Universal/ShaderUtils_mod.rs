use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ShaderUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ShaderUtils", feature = "UnityEngine+Rendering+Universal+ShaderUtils")]
    class ShaderUtils: __il::Il2CppObject {
        methods {
            static fn GetEnumFromPath(path: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Rendering::Universal::ShaderPathID;
            static fn GetShaderPath(id: crate::UnityEngine::Rendering::Universal::ShaderPathID) -> __il::Gc<__il::Il2CppString>;
            static fn IsLWShader(shader: __il::Gc<crate::UnityEngine::Shader>) -> bool;
            static fn get_PersistentDeltaTime() -> f32;
        }
    }
}
