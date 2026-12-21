use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualTreeHierarchyFlagsUpdater")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualTreeHierarchyFlagsUpdater", feature = "UnityEngine+UIElements+VisualTreeHierarchyFlagsUpdater")]
    class VisualTreeHierarchyFlagsUpdater: crate::UnityEngine::UIElements::BaseVisualTreeUpdater {
        fields {
            pub m_Version: u32,
            pub m_LastVersion: u32,
        }
        methods {
            static fn DirtyBoundingBoxHierarchy(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            static fn DirtyChildrenHierarchy(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, mustDirtyFlags: crate::UnityEngine::UIElements::VisualElementFlags);
            static fn DirtyParentHierarchy(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, flags: crate::UnityEngine::UIElements::VisualElementFlags);
            static fn GetChildrenMustDirtyFlags(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, versionChangeType: crate::UnityEngine::UIElements::VersionChangeType) -> crate::UnityEngine::UIElements::VisualElementFlags;
            ctor fn New();
            virtual(15) fn OnVersionChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, versionChangeType: crate::UnityEngine::UIElements::VersionChangeType);
            virtual(14) fn Update();
            inst fn _ctor() = ".ctor";
            virtual(12) fn get_profilerMarker() -> crate::Unity::Profiling::ProfilerMarker;
        }
    }
}
