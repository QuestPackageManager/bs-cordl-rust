use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeReferenceDisposeJob")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeReferenceDisposeJob", feature = "Unity+Collections+NativeReferenceDisposeJob")]
    struct NativeReferenceDisposeJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Data: crate::Unity::Collections::NativeReferenceDispose,
        }
        methods {
            inst fn Execute();
        }
    }
}
