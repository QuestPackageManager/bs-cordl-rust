use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+BatchRendererGroupRuntimeAnalytic")]
cordl_type! {
    #[il2cpp("UnityEngine", "BatchRendererGroupRuntimeAnalytic", feature = "UnityEngine+BatchRendererGroupRuntimeAnalytic")]
    class BatchRendererGroupRuntimeAnalytic: crate::UnityEngine::Analytics::AnalyticsEventBase, fields_at = 0x2c {
        fields {
            pub brgRuntimeStatus: i32,
        }
        methods {
            static fn CreateBatchRendererGroupRuntimeAnalytic() -> __il::Gc<crate::UnityEngine::BatchRendererGroupRuntimeAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
