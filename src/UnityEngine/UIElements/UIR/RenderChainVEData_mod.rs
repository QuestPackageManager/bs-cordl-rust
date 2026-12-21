use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+RenderChainVEData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "RenderChainVEData", feature = "UnityEngine+UIElements+UIR+RenderChainVEData")]
    struct RenderChainVEData {
        fields {
            pub prev: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub next: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub groupTransformAncestor: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub boneTransformAncestor: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub prevDirty: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub nextDirty: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub flags: crate::UnityEngine::UIElements::UIR::RenderDataFlags,
            pub hierarchyDepth: i32,
            pub dirtiedValues: crate::UnityEngine::UIElements::UIR::RenderDataDirtyTypes,
            pub dirtyID: u32,
            pub firstHeadCommand: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>,
            pub lastHeadCommand: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>,
            pub firstTailCommand: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>,
            pub lastTailCommand: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>,
            pub localFlipsWinding: bool,
            pub localTransformScaleZero: bool,
            pub worldFlipsWinding: bool,
            pub worldTransformScaleZero: bool,
            pub clipMethod: crate::UnityEngine::UIElements::UIR::ClipMethod,
            pub childrenStencilRef: i32,
            pub childrenMaskDepth: i32,
            pub headMesh: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>,
            pub tailMesh: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>,
            pub verticesSpace: crate::UnityEngine::Matrix4x4,
            pub transformID: crate::UnityEngine::UIElements::UIR::BMPAlloc,
            pub clipRectID: crate::UnityEngine::UIElements::UIR::BMPAlloc,
            pub opacityID: crate::UnityEngine::UIElements::UIR::BMPAlloc,
            pub textCoreSettingsID: crate::UnityEngine::UIElements::UIR::BMPAlloc,
            pub colorID: crate::UnityEngine::UIElements::UIR::BMPAlloc,
            pub backgroundColorID: crate::UnityEngine::UIElements::UIR::BMPAlloc,
            pub borderLeftColorID: crate::UnityEngine::UIElements::UIR::BMPAlloc,
            pub borderTopColorID: crate::UnityEngine::UIElements::UIR::BMPAlloc,
            pub borderRightColorID: crate::UnityEngine::UIElements::UIR::BMPAlloc,
            pub borderBottomColorID: crate::UnityEngine::UIElements::UIR::BMPAlloc,
            pub tintColorID: crate::UnityEngine::UIElements::UIR::BMPAlloc,
            pub compositeOpacity: f32,
            pub backgroundAlpha: f32,
            pub textures: __il::Gc<crate::UnityEngine::UIElements::UIR::BasicNode_1<crate::UnityEngine::UIElements::UIR::TextureEntry>>,
            pub pendingRepaint: bool,
            pub pendingHierarchicalRepaint: bool,
        }
        methods {
            static fn AllocatesID(alloc: crate::UnityEngine::UIElements::UIR::BMPAlloc) -> bool;
            static fn InheritsID(alloc: crate::UnityEngine::UIElements::UIR::BMPAlloc) -> bool;
            inst fn get_hasExtraData() -> bool;
            inst fn get_hasExtraMeshes() -> bool;
            inst fn get_isGroupTransform() -> bool;
            inst fn get_isIgnoringDynamicColorHint() -> bool;
            inst fn get_isInChain() -> bool;
            inst fn get_lastTailOrHeadCommand() -> __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>;
        }
    }
}
