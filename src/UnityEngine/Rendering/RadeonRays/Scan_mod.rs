use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+Scan")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "Scan", feature = "UnityEngine+Rendering+RadeonRays+Scan")]
    class Scan: __il::Il2CppObject {
        fields {
            pub shaderScan: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub kernelScan: i32,
            pub shaderReduce: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub kernelReduce: i32,
        }
        consts {
            kGroupSize: u32 = 256u32;
            kKeysPerGroup: u32 = 1024u32;
            kKeysPerThread: u32 = 4u32;
        }
        methods {
            inst fn Execute(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, buffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>, inputKeysOffset: u32, outputKeysOffset: u32, scratchDataOffset: u32, _cordl_size: u32);
            static fn GetScratchDataSizeInDwords(_cordl_size: u32) -> u64;
            ctor fn New(shaders: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::RadeonRaysShaders>);
            inst fn SetState(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, shader: __il::Gc<crate::UnityEngine::ComputeShader>, kernelIndex: i32, _cordl_size: u32, buffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>, inputKeysOffset: u32, scratchDataOffset: u32, outputKeysOffset: u32);
            inst fn _ctor(shaders: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::RadeonRaysShaders>) = ".ctor";
        }
    }
}
