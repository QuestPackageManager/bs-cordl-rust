use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeListDisposeJob")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeListDisposeJob", feature = "Unity+Collections+NativeListDisposeJob")]
    struct NativeListDisposeJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Data: crate::Unity::Collections::NativeListDispose,
        }
        methods {
            inst fn Execute();
        }
    }
}
