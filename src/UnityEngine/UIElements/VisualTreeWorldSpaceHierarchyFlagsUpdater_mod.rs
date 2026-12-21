use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualTreeWorldSpaceHierarchyFlagsUpdater")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualTreeWorldSpaceHierarchyFlagsUpdater", feature = "UnityEngine+UIElements+VisualTreeWorldSpaceHierarchyFlagsUpdater")]
    class VisualTreeWorldSpaceHierarchyFlagsUpdater: crate::UnityEngine::UIElements::VisualTreeHierarchyFlagsUpdater {
        methods {
            static fn DirtyBoundingBoxHierarchy(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            static fn DirtyParentHierarchy(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, flags: crate::UnityEngine::UIElements::VisualElementFlags);
            static fn GetParentMustDirtyFlags(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> crate::UnityEngine::UIElements::VisualElementFlags;
            ctor fn New();
            virtual(15) fn OnVersionChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, versionChangeType: crate::UnityEngine::UIElements::VersionChangeType);
            virtual(14) fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
