use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeTextDisposeJob")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeTextDisposeJob", feature = "Unity+Collections+NativeTextDisposeJob")]
    struct NativeTextDisposeJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Data: crate::Unity::Collections::NativeTextDispose,
        }
        methods {
            inst fn Execute();
        }
    }
}
