use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+Common")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "Common", feature = "UnityEngine+Rendering+RadeonRays+Common")]
    class Common: __il::Il2CppObject {
        methods {
            static fn CeilDivide(val: u32, div: u32) -> u32;
            static fn EnableKeyword(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, shader: __il::Gc<crate::UnityEngine::ComputeShader>, keyword: __il::Gc<__il::Il2CppString>, enable: bool);
        }
    }
}
