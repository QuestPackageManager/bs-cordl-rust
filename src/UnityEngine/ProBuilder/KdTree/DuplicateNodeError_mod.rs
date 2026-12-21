use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+KdTree+DuplicateNodeError")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.KdTree", "DuplicateNodeError", feature = "UnityEngine+ProBuilder+KdTree+DuplicateNodeError")]
    class DuplicateNodeError: crate::System::Exception {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
