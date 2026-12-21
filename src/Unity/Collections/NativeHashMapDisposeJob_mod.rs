use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeHashMapDisposeJob")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeHashMapDisposeJob", feature = "Unity+Collections+NativeHashMapDisposeJob")]
    struct NativeHashMapDisposeJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Data: crate::Unity::Collections::NativeHashMapDispose,
        }
        methods {
            inst fn Execute();
        }
    }
}
