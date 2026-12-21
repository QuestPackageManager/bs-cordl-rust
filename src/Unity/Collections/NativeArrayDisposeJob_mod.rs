use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeArrayDisposeJob")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeArrayDisposeJob", feature = "Unity+Collections+NativeArrayDisposeJob")]
    struct NativeArrayDisposeJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Data: crate::Unity::Collections::NativeArrayDispose,
        }
        methods {
            inst fn Execute();
            static fn RegisterNativeArrayDisposeJobReflectionData();
        }
    }
}
