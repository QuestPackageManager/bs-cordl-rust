use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolumeDebug")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumeDebug", feature = "UnityEngine+Rendering+ProbeVolumeDebug")]
    class ProbeVolumeDebug: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IDebugData,
        }
        fields {
            pub drawProbes: bool,
            pub drawBricks: bool,
            pub drawCells: bool,
            pub realtimeSubdivision: bool,
            pub subdivisionCellUpdatePerFrame: i32,
            pub subdivisionDelayInSeconds: f32,
            pub probeShading: crate::UnityEngine::Rendering::DebugProbeShadingMode,
            pub probeSize: f32,
            pub subdivisionViewCullingDistance: f32,
            pub probeCullingDistance: f32,
            pub maxSubdivToVisualize: i32,
            pub minSubdivToVisualize: i32,
            pub exposureCompensation: f32,
            pub drawProbeSamplingDebug: bool,
            pub probeSamplingDebugSize: f32,
            pub debugWithSamplingNoise: bool,
            pub samplingRenderingLayer: u32,
            pub drawVirtualOffsetPush: bool,
            pub offsetSize: f32,
            pub freezeStreaming: bool,
            pub displayCellStreamingScore: bool,
            pub displayIndexFragmentation: bool,
            pub otherStateIndex: i32,
            pub verboseStreamingLog: bool,
            pub debugStreaming: bool,
            pub autoDrawProbes: bool,
            pub isolationProbeDebug: bool,
            pub visibleLayers: u8,
        }
        methods {
            inst fn GetReset() -> __il::Gc<crate::System::Action>;
            inst fn Init();
            ctor fn New();
            inst fn _GetReset_b__32_0() = "<GetReset>b__32_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
