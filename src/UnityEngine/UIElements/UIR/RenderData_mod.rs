use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+RenderData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "RenderData", feature = "UnityEngine+UIElements+UIR+RenderData")]
    class RenderData: __il::Il2CppObject {
        fields {
            pub owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub renderTree: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTree>,
            pub parent: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
            pub prevSibling: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
            pub nextSibling: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
            pub firstChild: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
            pub lastChild: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
            pub groupTransformAncestor: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
            pub boneTransformAncestor: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
            pub prevDirty: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
            pub nextDirty: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
            pub flags: crate::UnityEngine::UIElements::UIR::RenderDataFlags,
            pub depthInRenderTree: i32,
            pub dirtiedValues: crate::UnityEngine::UIElements::UIR::RenderDataDirtyTypes,
            pub dirtyID: u32,
            pub firstHeadCommand: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>,
            pub lastHeadCommand: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>,
            pub firstTailCommand: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>,
            pub lastTailCommand: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>,
            pub localFlipsWinding: bool,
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
            pub graphicEntries: __il::Gc<crate::UnityEngine::UIElements::UIR::BasicNode_1<crate::UnityEngine::UIElements::UIR::GraphicEntry>>,
            pub pendingRepaint: bool,
            pub pendingHierarchicalRepaint: bool,
            pub m_ClippingRect: crate::UnityEngine::Rect,
            pub m_ClippingRectMinusGroup: crate::UnityEngine::Rect,
            pub m_ClippingRectIsInfinite: bool,
        }
        methods {
            static fn AllocatesID(alloc: crate::UnityEngine::UIElements::UIR::BMPAlloc) -> bool;
            static fn GetLocalClippingRect(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, localRect: __il::ByRefMut<crate::UnityEngine::Rect>);
            static fn InheritsID(alloc: crate::UnityEngine::UIElements::UIR::BMPAlloc) -> bool;
            inst fn Init();
            static fn IntersectClipRects(rect: crate::UnityEngine::Rect, parentRect: crate::UnityEngine::Rect) -> crate::UnityEngine::Rect;
            ctor fn New();
            inst fn Reset();
            inst fn UpdateClippingRect();
            inst fn _ctor() = ".ctor";
            inst fn get_clippingRect() -> crate::UnityEngine::Rect;
            inst fn get_clippingRectIsInfinite() -> bool;
            inst fn get_clippingRectMinusGroup() -> crate::UnityEngine::Rect;
            inst fn get_hasExtraData() -> bool;
            inst fn get_hasExtraMeshes() -> bool;
            inst fn get_isClippingRectDirty() -> bool;
            inst fn get_isGroupTransform() -> bool;
            inst fn get_isIgnoringDynamicColorHint() -> bool;
            inst fn get_isNestedRenderTreeRoot() -> bool;
            inst fn get_isSubTreeQuad() -> bool;
            inst fn set_clippingRect(value: crate::UnityEngine::Rect);
            inst fn set_clippingRectIsInfinite(value: bool);
            inst fn set_clippingRectMinusGroup(value: crate::UnityEngine::Rect);
        }
    }
}
