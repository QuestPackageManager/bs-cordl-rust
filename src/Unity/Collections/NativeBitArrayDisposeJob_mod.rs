use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeBitArrayDisposeJob")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeBitArrayDisposeJob", feature = "Unity+Collections+NativeBitArrayDisposeJob")]
    struct NativeBitArrayDisposeJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Data: crate::Unity::Collections::NativeBitArrayDispose,
        }
        methods {
            inst fn Execute();
        }
    }
}
