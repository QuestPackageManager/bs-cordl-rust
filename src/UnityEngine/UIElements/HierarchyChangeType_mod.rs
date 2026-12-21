use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+HierarchyChangeType")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "HierarchyChangeType")]
    enum HierarchyChangeType: i32 {
        AddedToParent = 0i32,
        AttachedToPanel = 3i32,
        ChildrenReordered = 2i32,
        DetachedFromPanel = 4i32,
        RemovedFromParent = 1i32,
    }
}
