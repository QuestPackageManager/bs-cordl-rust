use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Canvas")]
cordl_type! {
    #[il2cpp("UnityEngine", "Canvas", feature = "UnityEngine+Canvas")]
    class Canvas: crate::UnityEngine::Behaviour, marker = UnityObject {
        types {
            #[cfg(feature = "UnityEngine+Canvas+WillRenderCanvases")]
            pub WillRenderCanvases = crate::UnityEngine::Canvas_WillRenderCanvases;
        }
        methods {
            static fn BeginRenderExtraOverlays(displayIndex: i32);
            static fn EndRenderExtraOverlays(displayIndex: i32);
            static fn ForceUpdateCanvases();
            static fn GetDefaultCanvasMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            static fn GetDefaultCanvasMaterial_Injected() -> crate::System::IntPtr;
            static fn GetDefaultCanvasTextMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            static fn GetDefaultCanvasTextMaterial_Injected() -> crate::System::IntPtr;
            static fn GetETC1SupportedCanvasMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            static fn GetETC1SupportedCanvasMaterial_Injected() -> crate::System::IntPtr;
            ctor fn New();
            static fn RenderExtraOverlaysBefore(displayIndex: i32, sortingOrder: i32);
            static fn SendPreWillRenderCanvases();
            static fn SendWillRenderCanvases();
            static fn SetExternalCanvasEnabled(enabled: bool);
            inst fn UpdateCanvasRectTransform(alignWithCamera: bool);
            static fn UpdateCanvasRectTransform_Injected(_unity_self: crate::System::IntPtr, alignWithCamera: bool);
            inst fn _ctor() = ".ctor";
            static fn add_preWillRenderCanvases(value: __il::Gc<crate::UnityEngine::Canvas_WillRenderCanvases>);
            static fn add_willRenderCanvases(value: __il::Gc<crate::UnityEngine::Canvas_WillRenderCanvases>);
            inst fn get_additionalShaderChannels() -> crate::UnityEngine::AdditionalCanvasShaderChannels;
            static fn get_additionalShaderChannels_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::AdditionalCanvasShaderChannels;
            inst fn get_cachedSortingLayerValue() -> i32;
            static fn get_cachedSortingLayerValue_Injected(_unity_self: crate::System::IntPtr) -> i32;
            static fn get_externBeginRenderOverlays() -> __il::Gc<crate::System::Action_1<i32>>;
            static fn get_externEndRenderOverlays() -> __il::Gc<crate::System::Action_1<i32>>;
            static fn get_externRenderOverlaysBefore() -> __il::Gc<crate::System::Action_2<i32, i32>>;
            inst fn get_isRootCanvas() -> bool;
            static fn get_isRootCanvas_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_normalizedSortingGridSize() -> f32;
            static fn get_normalizedSortingGridSize_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_overridePixelPerfect() -> bool;
            static fn get_overridePixelPerfect_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_overrideSorting() -> bool;
            static fn get_overrideSorting_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_pixelPerfect() -> bool;
            static fn get_pixelPerfect_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_pixelRect() -> crate::UnityEngine::Rect;
            static fn get_pixelRect_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Rect>);
            inst fn get_planeDistance() -> f32;
            static fn get_planeDistance_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_referencePixelsPerUnit() -> f32;
            static fn get_referencePixelsPerUnit_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_renderMode() -> crate::UnityEngine::RenderMode;
            static fn get_renderMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::RenderMode;
            inst fn get_renderOrder() -> i32;
            static fn get_renderOrder_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_renderingDisplaySize() -> crate::UnityEngine::Vector2;
            static fn get_renderingDisplaySize_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            inst fn get_rootCanvas() -> __il::Gc<crate::UnityEngine::Canvas>;
            static fn get_rootCanvas_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_scaleFactor() -> f32;
            static fn get_scaleFactor_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_sortingGridNormalizedSize() -> i32;
            static fn get_sortingGridNormalizedSize_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_sortingLayerID() -> i32;
            static fn get_sortingLayerID_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_sortingLayerName() -> __il::Gc<__il::Il2CppString>;
            static fn get_sortingLayerName_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn get_sortingOrder() -> i32;
            static fn get_sortingOrder_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_targetDisplay() -> i32;
            static fn get_targetDisplay_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_updateRectTransformForStandalone() -> crate::UnityEngine::StandaloneRenderResize;
            static fn get_updateRectTransformForStandalone_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::StandaloneRenderResize;
            inst fn get_vertexColorAlwaysGammaSpace() -> bool;
            static fn get_vertexColorAlwaysGammaSpace_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_worldCamera() -> __il::Gc<crate::UnityEngine::Camera>;
            static fn get_worldCamera_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn remove_preWillRenderCanvases(value: __il::Gc<crate::UnityEngine::Canvas_WillRenderCanvases>);
            static fn remove_willRenderCanvases(value: __il::Gc<crate::UnityEngine::Canvas_WillRenderCanvases>);
            inst fn set_additionalShaderChannels(value: crate::UnityEngine::AdditionalCanvasShaderChannels);
            static fn set_additionalShaderChannels_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::AdditionalCanvasShaderChannels);
            static fn set_externBeginRenderOverlays(value: __il::Gc<crate::System::Action_1<i32>>);
            static fn set_externEndRenderOverlays(value: __il::Gc<crate::System::Action_1<i32>>);
            static fn set_externRenderOverlaysBefore(value: __il::Gc<crate::System::Action_2<i32, i32>>);
            inst fn set_normalizedSortingGridSize(value: f32);
            static fn set_normalizedSortingGridSize_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_overridePixelPerfect(value: bool);
            static fn set_overridePixelPerfect_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_overrideSorting(value: bool);
            static fn set_overrideSorting_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_pixelPerfect(value: bool);
            static fn set_pixelPerfect_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_planeDistance(value: f32);
            static fn set_planeDistance_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_referencePixelsPerUnit(value: f32);
            static fn set_referencePixelsPerUnit_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_renderMode(value: crate::UnityEngine::RenderMode);
            static fn set_renderMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::RenderMode);
            inst fn set_scaleFactor(value: f32);
            static fn set_scaleFactor_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_sortingGridNormalizedSize(value: i32);
            static fn set_sortingGridNormalizedSize_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_sortingLayerID(value: i32);
            static fn set_sortingLayerID_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_sortingLayerName(value: __il::Gc<__il::Il2CppString>);
            static fn set_sortingLayerName_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn set_sortingOrder(value: i32);
            static fn set_sortingOrder_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_targetDisplay(value: i32);
            static fn set_targetDisplay_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_updateRectTransformForStandalone(value: crate::UnityEngine::StandaloneRenderResize);
            static fn set_updateRectTransformForStandalone_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::StandaloneRenderResize);
            inst fn set_vertexColorAlwaysGammaSpace(value: bool);
            static fn set_vertexColorAlwaysGammaSpace_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_worldCamera(value: __il::Gc<crate::UnityEngine::Camera>);
            static fn set_worldCamera_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Canvas+WillRenderCanvases")]
cordl_type! {
    #[il2cpp("UnityEngine", "Canvas/WillRenderCanvases", feature = "UnityEngine+Canvas+WillRenderCanvases")]
    class Canvas_WillRenderCanvases: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
