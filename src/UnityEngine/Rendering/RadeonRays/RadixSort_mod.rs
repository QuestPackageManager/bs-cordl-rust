use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+RadixSort")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "RadixSort", feature = "UnityEngine+Rendering+RadeonRays+RadixSort")]
    class RadixSort: __il::Il2CppObject {
        fields {
            pub shaderBitHistogram: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub kernelBitHistogram: i32,
            pub shaderScatter: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub kernelScatter: i32,
            pub scan: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::Scan>,
        }
        consts {
            kGroupSize: u32 = 256u32;
            kKeysPerGroup: u32 = 1024u32;
            kKeysPerThread: u32 = 4u32;
            kNumBitsPerPass: i32 = 4i32;
        }
        methods {
            inst fn Execute(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, buffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>, inputKeysOffset: u32, outputKeysOffset: u32, inputValuesOffset: u32, outputValuesOffset: u32, scratchDataOffset: u32, _cordl_size: u32);
            static fn GetScratchDataSizeInDwords(_cordl_size: u32) -> u64;
            ctor fn New(shaders: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::RadeonRaysShaders>);
            inst fn _ctor(shaders: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::RadeonRaysShaders>) = ".ctor";
        }
    }
}
