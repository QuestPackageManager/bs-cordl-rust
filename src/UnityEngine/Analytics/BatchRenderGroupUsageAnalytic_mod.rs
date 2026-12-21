use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Analytics+BatchRenderGroupUsageAnalytic")]
cordl_type! {
    #[il2cpp("UnityEngine.Analytics", "BatchRenderGroupUsageAnalytic", feature = "UnityEngine+Analytics+BatchRenderGroupUsageAnalytic")]
    class BatchRenderGroupUsageAnalytic: crate::UnityEngine::Analytics::AnalyticsEventBase, fields_at = 0x2c {
        fields {
            pub maxBRGInstance: i32,
            pub maxMeshCount: i32,
            pub maxMaterialCount: i32,
            pub maxDrawCommandBatch: i32,
        }
        methods {
            static fn CreateBatchRenderGroupUsageAnalytic() -> __il::Gc<crate::UnityEngine::Analytics::BatchRenderGroupUsageAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
