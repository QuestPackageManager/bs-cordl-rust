use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ZBinningJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ZBinningJob", feature = "UnityEngine+Rendering+Universal+ZBinningJob")]
    struct ZBinningJob {
        implements {
            crate::Unity::Jobs::IJobFor,
        }
        fields {
            pub bins: crate::Unity::Collections::NativeArray_1<u32>,
            pub minMaxZs: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float2>,
            pub zBinScale: f32,
            pub zBinOffset: f32,
            pub binCount: i32,
            pub wordsPerTile: i32,
            pub lightCount: i32,
            pub reflectionProbeCount: i32,
            pub batchCount: i32,
            pub viewCount: i32,
            pub isOrthographic: bool,
        }
        consts {
            batchSize: i32 = 128i32;
            headerLength: i32 = 2i32;
        }
        methods {
            static fn DecodeHeader(zBin: u32) -> crate::System::ValueTuple_2<u32, u32>;
            static fn EncodeHeader(min: u32, max: u32) -> u32;
            inst fn Execute(jobIndex: i32);
            inst fn FillZBins(binStart: i32, binEnd: i32, itemStart: i32, itemEnd: i32, headerIndex: i32, itemOffset: i32, binOffset: i32);
        }
    }
}
