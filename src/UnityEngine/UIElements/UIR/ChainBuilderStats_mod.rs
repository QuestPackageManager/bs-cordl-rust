use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+ChainBuilderStats")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "ChainBuilderStats", feature = "UnityEngine+UIElements+UIR+ChainBuilderStats")]
    struct ChainBuilderStats {
        fields {
            pub elementsAdded: u32,
            pub elementsRemoved: u32,
            pub recursiveClipUpdates: u32,
            pub recursiveClipUpdatesExpanded: u32,
            pub nonRecursiveClipUpdates: u32,
            pub recursiveTransformUpdates: u32,
            pub recursiveTransformUpdatesExpanded: u32,
            pub recursiveOpacityUpdates: u32,
            pub recursiveOpacityUpdatesExpanded: u32,
            pub opacityIdUpdates: u32,
            pub colorUpdates: u32,
            pub colorUpdatesExpanded: u32,
            pub recursiveVisualUpdates: u32,
            pub recursiveVisualUpdatesExpanded: u32,
            pub nonRecursiveVisualUpdates: u32,
            pub dirtyProcessed: u32,
            pub nudgeTransformed: u32,
            pub boneTransformed: u32,
            pub skipTransformed: u32,
            pub visualUpdateTransformed: u32,
            pub updatedMeshAllocations: u32,
            pub newMeshAllocations: u32,
            pub groupTransformElementsChanged: u32,
        }
    }
}
