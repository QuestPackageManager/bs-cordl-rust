use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+TileRangeExpansionJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "TileRangeExpansionJob", feature = "UnityEngine+Rendering+Universal+TileRangeExpansionJob")]
    struct TileRangeExpansionJob {
        implements {
            crate::Unity::Jobs::IJobFor,
        }
        fields {
            pub tileRanges: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::Universal::InclusiveRange>,
            pub tileMasks: crate::Unity::Collections::NativeArray_1<u32>,
            pub rangesPerItem: i32,
            pub itemsPerTile: i32,
            pub wordsPerTile: i32,
            pub tileResolution: crate::Unity::Mathematics::int2,
        }
        methods {
            inst fn Execute(jobIndex: i32);
        }
    }
}
