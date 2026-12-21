use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualElementFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualElementFlags")]
    enum VisualElementFlags: i32 {
        BoundingBoxDirtiedSinceLastLayoutPass = 4194304i32,
        BoundingBoxDirty = 8i32,
        CompositeRoot = 128i32,
        DetachedDataSource = 262144i32,
        DisableClipping = 1024i32,
        DisableRendering = 16384i32,
        EnableViewDataPersistence = 512i32,
        EventInterestParentCategoriesDirty = 32i32,
        HierarchyDisplayed = 4096i32,
        Init = 458815i32,
        IsWorldSpaceRootUIDocument = 1048576i32,
        LayoutManual = 64i32,
        LocalBounds3DDirty = 65536i32,
        LocalBoundsWithoutNested3DDirty = 131072i32,
        Needs3DBounds = 32768i32,
        NeedsAttachToPanelEvent = 2048i32,
        PointerCapture = 524288i32,
        ReceivesHierarchyGeometryChangedEvents = 2097152i32,
        RequireMeasureFunction = 256i32,
        StyleInitialized = 8192i32,
        WorldBoundingBoxDirty = 16i32,
        WorldClipDirty = 4i32,
        WorldTransformDirty = 1i32,
        WorldTransformInverseDirty = 2i32,
    }
}
