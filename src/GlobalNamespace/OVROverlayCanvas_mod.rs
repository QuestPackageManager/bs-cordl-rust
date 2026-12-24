use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVROverlayCanvas")]
cordl_type! {
    #[il2cpp("", "OVROverlayCanvas", feature = "OVROverlayCanvas")]
    class OVROverlayCanvas: crate::GlobalNamespace::OVRRayTransformer, marker = UnityObject {
        fields {
            pub _rectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _canvas: __il::Gc<crate::UnityEngine::Canvas>,
            pub _camera: __il::Gc<crate::UnityEngine::Camera>,
            pub _overlay: __il::Gc<crate::GlobalNamespace::OVROverlay>,
            pub _meshRenderer: __il::Gc<crate::UnityEngine::MeshRenderer>,
            pub _meshGenerator: __il::Gc<crate::GlobalNamespace::OVROverlayMeshGenerator>,
            pub _renderTexture: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub _imposterMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _optimalResolutionInitialized: bool,
            pub _optimalResolutionWidth: f32,
            pub _optimalResolutionHeight: f32,
            pub _lastPixelWidth: i32,
            pub _lastPixelHeight: i32,
            pub _imposterTextureOffset: crate::UnityEngine::Vector2,
            pub _imposterTextureScale: crate::UnityEngine::Vector2,
            pub _hasRenderedFirstFrame: bool,
            pub _useTempRT: bool,
            pub _scaleViewport: bool,
            pub maxTextureSize: i32,
            pub renderInterval: i32,
            pub renderIntervalFrameOffset: i32,
            pub expensive: bool,
            pub layer: i32,
            pub opacity: crate::GlobalNamespace::OVROverlayCanvas_DrawMode,
            pub shape: crate::GlobalNamespace::OVROverlayCanvas_CanvasShape,
            pub curveRadius: f32,
            pub overlapMask: bool,
            pub _overlayEnabled: bool,
        }
        consts {
            kOptimalResolutionScale: f32 = 2f32;
        }
        types {
            #[cfg(feature = "OVROverlayCanvas+CanvasShape")]
            pub CanvasShape = crate::GlobalNamespace::OVROverlayCanvas_CanvasShape;
            #[cfg(feature = "OVROverlayCanvas+DrawMode")]
            pub DrawMode = crate::GlobalNamespace::OVROverlayCanvas_DrawMode;
        }
        methods {
            inst fn ApplyViewportScale();
            inst fn CalculateCurveViewBillboardMatrix(mainCamera: __il::Gc<crate::UnityEngine::Camera>) -> crate::UnityEngine::Matrix4x4;
            inst fn InitializeRenderTexture();
            inst fn LateUpdate();
            static fn LineCircleIntersection(p1: crate::UnityEngine::Vector2, dp: crate::UnityEngine::Vector2, center: crate::UnityEngine::Vector2, radius: f32, distance: __il::ByRefMut<f32>) -> bool;
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnValidate();
            inst fn RenderCamera();
            virtual(5) fn ShouldRender() -> bool;
            inst fn Start();
            virtual(4) fn TransformRay(ray: crate::UnityEngine::Ray) -> crate::UnityEngine::Ray;
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_overlayEnabled() -> bool;
            inst fn set_overlayEnabled(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_OVROverlayCanvas+CanvasShape")]
cordl_type! {
    #[il2cpp("", "OVROverlayCanvas/CanvasShape")]
    enum OVROverlayCanvas_CanvasShape: i32 {
        Curved = 1i32,
        Flat = 0i32,
    }
}
#[cfg(feature = "cordl_class_OVROverlayCanvas+DrawMode")]
cordl_type! {
    #[il2cpp("", "OVROverlayCanvas/DrawMode")]
    enum OVROverlayCanvas_DrawMode: i32 {
        AlphaToMask = 4i32,
        Opaque = 0i32,
        OpaqueWithClip = 1i32,
        TransparentCorrectAlpha = 3i32,
        TransparentDefaultAlpha = 2i32,
    }
}
