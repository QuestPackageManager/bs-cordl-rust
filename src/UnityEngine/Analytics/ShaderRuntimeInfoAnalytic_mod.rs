use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Analytics+ShaderRuntimeInfoAnalytic")]
cordl_type! {
    #[il2cpp("UnityEngine.Analytics", "ShaderRuntimeInfoAnalytic", feature = "UnityEngine+Analytics+ShaderRuntimeInfoAnalytic")]
    class ShaderRuntimeInfoAnalytic: crate::UnityEngine::Analytics::AnalyticsEventBase {
        fields {
            pub VariantsRequested: i64,
            pub VariantsRequestedMissing: i64,
            pub VariantsRequestedUnsupported: i64,
            pub VariantsRequestedCompiled: i64,
            pub VariantsRequestedViaWarmup: i64,
            pub VariantsUnused: i64,
            pub VariantsCompilationTimeTotal: i32,
            pub VariantsCompilationTimeMax: i32,
            pub VariantsCompilationTimeMedian: i32,
            pub VariantsWarmupTimeTotal: i32,
            pub VariantsWarmupTimeMax: i32,
            pub VariantsWarmupTimeMedian: i32,
            pub UseProgressiveWarmup: bool,
            pub ShaderChunkSizeMin: i32,
            pub ShaderChunkSizeMax: i32,
            pub ShaderChunkSizeAvg: i32,
            pub ShaderChunkCountMin: i32,
            pub ShaderChunkCountMax: i32,
            pub ShaderChunkCountAvg: i32,
        }
        methods {
            static fn CreateShaderRuntimeInfoAnalytic() -> __il::Gc<crate::UnityEngine::Analytics::ShaderRuntimeInfoAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
