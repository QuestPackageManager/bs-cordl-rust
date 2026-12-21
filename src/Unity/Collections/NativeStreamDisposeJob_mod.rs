use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeStreamDisposeJob")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeStreamDisposeJob", feature = "Unity+Collections+NativeStreamDisposeJob")]
    struct NativeStreamDisposeJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Data: crate::Unity::Collections::NativeStreamDispose,
        }
        methods {
            inst fn Execute();
        }
    }
}
