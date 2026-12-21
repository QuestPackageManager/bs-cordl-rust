use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+CollectionAccessType")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "CollectionAccessType")]
    enum CollectionAccessType: i32 {
        ModifyExistingContent = 2i32,
        None = 0i32,
        Read = 1i32,
        UpdatedContent = 6i32,
    }
}
