use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVROverlay")]
cordl_type! {
    #[il2cpp("", "OVROverlay", feature = "OVROverlay")]
    class OVROverlay: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub currentOverlayType: crate::GlobalNamespace::OVROverlay_OverlayType,
            pub isDynamic: bool,
            pub isProtectedContent: bool,
            pub srcRectLeft: crate::UnityEngine::Rect,
            pub srcRectRight: crate::UnityEngine::Rect,
            pub destRectLeft: crate::UnityEngine::Rect,
            pub destRectRight: crate::UnityEngine::Rect,
            pub invertTextureRects: bool,
            pub textureRectMatrix: crate::GlobalNamespace::OVRPlugin_TextureRectMatrixf,
            pub overrideTextureRectMatrix: bool,
            pub overridePerLayerColorScaleAndOffset: bool,
            pub colorScale: crate::UnityEngine::Vector4,
            pub colorOffset: crate::UnityEngine::Vector4,
            pub useExpensiveSuperSample: bool,
            pub useExpensiveSharpen: bool,
            pub hidden: bool,
            pub isExternalSurface: bool,
            pub externalSurfaceWidth: i32,
            pub externalSurfaceHeight: i32,
            pub compositionDepth: i32,
            pub layerCompositionDepth: i32,
            pub noDepthBufferTesting: bool,
            pub layerTextureFormat: crate::GlobalNamespace::OVRPlugin_EyeTextureFormat,
            pub currentOverlayShape: crate::GlobalNamespace::OVROverlay_OverlayShape,
            pub prevOverlayShape: crate::GlobalNamespace::OVROverlay_OverlayShape,
            pub textures: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Texture>>>,
            pub isAlphaPremultiplied: bool,
            pub useBicubicFiltering: bool,
            pub useLegacyCubemapRotation: bool,
            pub useEfficientSupersample: bool,
            pub useEfficientSharpen: bool,
            pub useAutomaticFiltering: bool,
            pub _previewInEditor: bool,
            pub texturePtrs: __il::Gc<__il::Il2CppArray<crate::System::IntPtr>>,
            pub externalSurfaceObject: crate::System::IntPtr,
            pub externalSurfaceObjectCreated: __il::Gc<crate::GlobalNamespace::OVROverlay_ExternalSurfaceObjectCreated>,
            pub isOverridePending: bool,
            pub _layerId_k__BackingField: i32,
            pub layerTextures: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVROverlay_LayerTexture>>,
            pub layerDesc: crate::GlobalNamespace::OVRPlugin_LayerDesc,
            pub stageCount: i32,
            pub layerIndex: i32,
            pub layerIdHandle: crate::System::Runtime::InteropServices::GCHandle,
            pub layerIdPtr: crate::System::IntPtr,
            pub frameIndex: i32,
            pub prevFrameIndex: i32,
            pub rend: __il::Gc<crate::UnityEngine::Renderer>,
            pub _commandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
            pub _blitMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub _isOverlayVisible_k__BackingField: bool,
            pub OpenVROverlayHandle: u64,
            pub OpenVRUVOffsetAndScale: crate::UnityEngine::Vector4,
            pub OpenVRMouseScale: crate::UnityEngine::Vector2,
            pub constructedOverlayXRDevice: crate::GlobalNamespace::OVRManager_XRDevice,
            pub xrDeviceConstructed: bool,
        }
        consts {
            maxInstances: i32 = 15i32;
        }
        types {
            #[cfg(feature = "OVROverlay+ExternalSurfaceObjectCreated")]
            pub ExternalSurfaceObjectCreated = crate::GlobalNamespace::OVROverlay_ExternalSurfaceObjectCreated;
            #[cfg(feature = "OVROverlay+LayerTexture")]
            pub LayerTexture = crate::GlobalNamespace::OVROverlay_LayerTexture;
            #[cfg(feature = "OVROverlay+OverlayShape")]
            pub OverlayShape = crate::GlobalNamespace::OVROverlay_OverlayShape;
            #[cfg(feature = "OVROverlay+OverlayType")]
            pub OverlayType = crate::GlobalNamespace::OVROverlay_OverlayType;
        }
        methods {
            inst fn Awake();
            inst fn BlitSubImage(src: __il::Gc<crate::UnityEngine::Texture>, width: i32, height: i32, mat: __il::Gc<crate::UnityEngine::Material>, rect: crate::UnityEngine::Rect);
            inst fn ComputePoseAndScale(pose: __il::ByRefMut<crate::GlobalNamespace::OVRPose>, scale: __il::ByRefMut<crate::UnityEngine::Vector3>, overlay: __il::ByRefMut<bool>, headLocked: __il::ByRefMut<bool>);
            inst fn ComputeSubmit(pose: __il::ByRefMut<crate::GlobalNamespace::OVRPose>, scale: __il::ByRefMut<crate::UnityEngine::Vector3>, overlay: __il::ByRefMut<bool>, headLocked: __il::ByRefMut<bool>) -> bool;
            inst fn CreateLayer(mipLevels: i32, sampleCount: i32, etFormat: crate::GlobalNamespace::OVRPlugin_EyeTextureFormat, flags: i32, _cordl_size: crate::GlobalNamespace::OVRPlugin_Sizei, shape: crate::GlobalNamespace::OVRPlugin_OverlayShape) -> bool;
            inst fn CreateLayerTextures(useMipmaps: bool, _cordl_size: crate::GlobalNamespace::OVRPlugin_Sizei, isHdr: bool) -> bool;
            inst fn DestroyLayer();
            inst fn DestroyLayerTextures();
            inst fn DisableImmediately();
            inst fn GetBlitRect(eyeId: i32, width: i32, height: i32, invertRect: bool) -> crate::UnityEngine::Rect;
            inst fn GetCurrentLayerDesc() -> crate::GlobalNamespace::OVRPlugin_LayerDesc;
            inst fn HandleBeginCameraRendering(context: crate::UnityEngine::Rendering::ScriptableRenderContext, camera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn HandlePreRender(camera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn InitOVROverlay();
            static fn IsPassthroughShape(shape: crate::GlobalNamespace::OVROverlay_OverlayShape) -> bool;
            inst fn LatchLayerTextures() -> bool;
            static fn NeedsTexturesForShape(shape: crate::GlobalNamespace::OVROverlay_OverlayShape) -> bool;
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OpenVROverlayUpdate(scale: crate::UnityEngine::Vector3, pose: crate::GlobalNamespace::OVRPose) -> bool;
            inst fn OverrideOverlayTextureInfo(srcTexture: __il::Gc<crate::UnityEngine::Texture>, nativePtr: crate::System::IntPtr, node: crate::UnityEngine::XR::XRNode);
            inst fn PopulateLayer(mipLevels: i32, isHdr: bool, _cordl_size: crate::GlobalNamespace::OVRPlugin_Sizei, sampleCount: i32, stage: i32) -> bool;
            inst fn ResetEditorPreview();
            inst fn SetPerLayerColorScaleAndOffset(scale: crate::UnityEngine::Vector4, offset: crate::UnityEngine::Vector4);
            inst fn SetSrcDestRects(srcLeft: crate::UnityEngine::Rect, srcRight: crate::UnityEngine::Rect, destLeft: crate::UnityEngine::Rect, destRight: crate::UnityEngine::Rect);
            inst fn SetupEditorPreview();
            inst fn SubmitLayer(overlay: bool, headLocked: bool, noDepthBufferTesting: bool, pose: crate::GlobalNamespace::OVRPose, scale: crate::UnityEngine::Vector3, frameIndex: i32) -> bool;
            inst fn TrySubmitLayer() -> bool;
            inst fn UpdateTextureRectMatrix();
            inst fn _ctor() = ".ctor";
            static fn get_OpenVROverlayKey() -> __il::Gc<__il::Il2CppString>;
            inst fn get_isOverlayVisible() -> bool;
            inst fn get_layerId() -> i32;
            inst fn get_layout() -> crate::GlobalNamespace::OVRPlugin_LayerLayout;
            inst fn get_previewInEditor() -> bool;
            inst fn get_texturesPerStage() -> i32;
            inst fn set_isOverlayVisible(value: bool);
            inst fn set_layerId(value: i32);
            inst fn set_previewInEditor(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_OVROverlay+ExternalSurfaceObjectCreated")]
cordl_type! {
    #[il2cpp("", "OVROverlay/ExternalSurfaceObjectCreated", feature = "OVROverlay+ExternalSurfaceObjectCreated")]
    class OVROverlay_ExternalSurfaceObjectCreated: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVROverlay+LayerTexture")]
cordl_type! {
    #[il2cpp("", "OVROverlay/LayerTexture", feature = "OVROverlay+LayerTexture")]
    struct OVROverlay_LayerTexture {
        fields {
            pub appTexture: __il::Gc<crate::UnityEngine::Texture>,
            pub appTexturePtr: crate::System::IntPtr,
            pub swapChain: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Texture>>>,
            pub swapChainPtr: __il::Gc<__il::Il2CppArray<crate::System::IntPtr>>,
        }
    }
}
#[cfg(feature = "cordl_class_OVROverlay+OverlayShape")]
cordl_type! {
    #[il2cpp("", "OVROverlay/OverlayShape")]
    enum OVROverlay_OverlayShape: i32 {
        Cubemap = 2i32,
        Cylinder = 1i32,
        Equirect = 5i32,
        Fisheye = 9i32,
        KeyboardHandsPassthrough = 10i32,
        KeyboardMaskedHandsPassthrough = 11i32,
        OffcenterCubemap = 4i32,
        Quad = 0i32,
        ReconstructionPassthrough = 7i32,
        SurfaceProjectedPassthrough = 8i32,
    }
}
#[cfg(feature = "cordl_class_OVROverlay+OverlayType")]
cordl_type! {
    #[il2cpp("", "OVROverlay/OverlayType")]
    enum OVROverlay_OverlayType: i32 {
        None = 0i32,
        Overlay = 2i32,
        Underlay = 1i32,
    }
}
