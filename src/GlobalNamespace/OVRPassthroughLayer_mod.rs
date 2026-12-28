use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRPassthroughLayer")]
cordl_type! {
    #[il2cpp("", "OVRPassthroughLayer", feature = "OVRPassthroughLayer")]
    class OVRPassthroughLayer: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub projectionSurfaceType: crate::GlobalNamespace::OVRPassthroughLayer_ProjectionSurfaceType,
            pub overlayType: crate::GlobalNamespace::OVROverlay_OverlayType,
            pub compositionDepth: i32,
            pub hidden: bool,
            pub overridePerLayerColorScaleAndOffset: bool,
            pub colorScale: crate::UnityEngine::Vector4,
            pub colorOffset: crate::UnityEngine::Vector4,
            pub PassthroughLayerResumed: __il::Gc<crate::System::Action>,
            pub passthroughLayerResumed: __il::Gc<crate::UnityEngine::Events::UnityEvent_1<__il::Gc<crate::GlobalNamespace::OVRPassthroughLayer>>>,
            pub colorMapEditorType_: crate::GlobalNamespace::OVRPassthroughLayer_ColorMapEditorType,
            pub colorMapEditorGradient: __il::Gc<crate::UnityEngine::Gradient>,
            pub colorMapEditorContrast: f32,
            pub colorMapEditorBrightness: f32,
            pub colorMapEditorPosterize: f32,
            pub colorMapEditorSaturation: f32,
            pub _colorLutSourceTexture: __il::Gc<crate::UnityEngine::Texture2D>,
            pub _colorLutTargetTexture: __il::Gc<crate::UnityEngine::Texture2D>,
            pub _lutWeight: f32,
            pub _flipLutY: bool,
            pub _settings: crate::GlobalNamespace::OVRPassthroughLayer_Settings,
            pub cameraRig: __il::Gc<crate::GlobalNamespace::OVRCameraRig>,
            pub cameraRigInitialized: bool,
            pub auxGameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub passthroughOverlay: __il::Gc<crate::GlobalNamespace::OVROverlay>,
            pub surfaceGameObjects: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::GameObject>, crate::GlobalNamespace::OVRPassthroughLayer_PassthroughMeshInstance>>,
            pub deferredSurfaceGameObjects: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRPassthroughLayer_DeferredPassthroughMeshAddition>>,
            pub serializedSurfaceGeometry: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRPassthroughLayer_SerializedSurfaceGeometry>>,
            pub textureOpacity_: f32,
            pub edgeRenderingEnabled_: bool,
            pub edgeColor_: crate::UnityEngine::Color,
            pub colorMapType: crate::GlobalNamespace::OVRPlugin_InsightPassthroughColorMapType,
            pub styleDirty: bool,
            pub _stylesHandler: __il::Gc<crate::GlobalNamespace::OVRPassthroughLayer_StylesHandler>,
        }
        types {
            #[cfg(feature = "OVRPassthroughLayer+BCSStyleHandler")]
            pub BCSStyleHandler = crate::GlobalNamespace::OVRPassthroughLayer_BCSStyleHandler;
            #[cfg(feature = "OVRPassthroughLayer+BaseGeneratedStyleHandler")]
            pub BaseGeneratedStyleHandler = crate::GlobalNamespace::OVRPassthroughLayer_BaseGeneratedStyleHandler;
            #[cfg(feature = "OVRPassthroughLayer+ColorLutHandler")]
            pub ColorLutHandler = crate::GlobalNamespace::OVRPassthroughLayer_ColorLutHandler;
            #[cfg(feature = "OVRPassthroughLayer+ColorMapEditorType")]
            pub ColorMapEditorType = crate::GlobalNamespace::OVRPassthroughLayer_ColorMapEditorType;
            #[cfg(feature = "OVRPassthroughLayer+DeferredPassthroughMeshAddition")]
            pub DeferredPassthroughMeshAddition = crate::GlobalNamespace::OVRPassthroughLayer_DeferredPassthroughMeshAddition;
            #[cfg(feature = "OVRPassthroughLayer+IStyleHandler")]
            IStyleHandler = crate::GlobalNamespace::OVRPassthroughLayer_IStyleHandler;
            #[cfg(feature = "OVRPassthroughLayer+InterpolatedColorLutHandler")]
            pub InterpolatedColorLutHandler = crate::GlobalNamespace::OVRPassthroughLayer_InterpolatedColorLutHandler;
            #[cfg(feature = "OVRPassthroughLayer+MonoToMonoStyleHandler")]
            pub MonoToMonoStyleHandler = crate::GlobalNamespace::OVRPassthroughLayer_MonoToMonoStyleHandler;
            #[cfg(feature = "OVRPassthroughLayer+MonoToRgbaStyleHandler")]
            pub MonoToRgbaStyleHandler = crate::GlobalNamespace::OVRPassthroughLayer_MonoToRgbaStyleHandler;
            #[cfg(feature = "OVRPassthroughLayer+NoneStyleHandler")]
            pub NoneStyleHandler = crate::GlobalNamespace::OVRPassthroughLayer_NoneStyleHandler;
            #[cfg(feature = "OVRPassthroughLayer+PassthroughMeshInstance")]
            pub PassthroughMeshInstance = crate::GlobalNamespace::OVRPassthroughLayer_PassthroughMeshInstance;
            #[cfg(feature = "OVRPassthroughLayer+ProjectionSurfaceType")]
            pub ProjectionSurfaceType = crate::GlobalNamespace::OVRPassthroughLayer_ProjectionSurfaceType;
            #[cfg(feature = "OVRPassthroughLayer+SerializedSurfaceGeometry")]
            pub SerializedSurfaceGeometry = crate::GlobalNamespace::OVRPassthroughLayer_SerializedSurfaceGeometry;
            #[cfg(feature = "OVRPassthroughLayer+Settings")]
            pub Settings = crate::GlobalNamespace::OVRPassthroughLayer_Settings;
            #[cfg(feature = "OVRPassthroughLayer+StylesHandler")]
            pub StylesHandler = crate::GlobalNamespace::OVRPassthroughLayer_StylesHandler;
        }
        methods {
            inst fn AddDeferredSurfaceGeometries();
            inst fn AddSurfaceGeometry(obj: __il::Gc<crate::UnityEngine::GameObject>, updateTransform: bool);
            inst fn Awake();
            static fn ClampWeight(weight: f32) -> f32;
            inst fn CreateAndAddMesh(obj: __il::Gc<crate::UnityEngine::GameObject>, meshHandle: __il::ByRefMut<u64>, instanceHandle: __il::ByRefMut<u64>, localToWorld: __il::ByRefMut<crate::UnityEngine::Matrix4x4>) -> bool;
            static fn CreateNeutralColorMapGradient() -> __il::Gc<crate::UnityEngine::Gradient>;
            inst fn CreateOvrPluginStyleObject() -> crate::GlobalNamespace::OVRPlugin_InsightPassthroughStyle2;
            inst fn DestroySurfaceGeometries(addBackToDeferredQueue: bool);
            inst fn DisableColorMap();
            inst fn GetTransformMatrixForPassthroughSurfaceObject(worldFromObj: crate::UnityEngine::Matrix4x4) -> crate::UnityEngine::Matrix4x4;
            inst fn HasControlsBasedColorMap() -> bool;
            inst fn IsSurfaceGeometry(obj: __il::Gc<crate::UnityEngine::GameObject>) -> bool;
            inst fn IsUserDefinedAndDoesNotContainSurfaceGeometry() -> bool;
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnPassthroughLayerResumed(layerId: i32);
            inst fn RemoveSurfaceGeometry(obj: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn SetBrightnessContrastSaturation(brightness: f32, contrast: f32, saturation: f32);
            inst fn SetColorLut_OVRPassthroughColorLut_f32_1(lutSource: __il::Gc<crate::GlobalNamespace::OVRPassthroughColorLut>, lutTarget: __il::Gc<crate::GlobalNamespace::OVRPassthroughColorLut>, weight: f32) = "SetColorLut";
            inst fn SetColorLut_f32_0(lut: __il::Gc<crate::GlobalNamespace::OVRPassthroughColorLut>, weight: f32) = "SetColorLut";
            inst fn SetColorMap(values: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>);
            inst fn SetColorMapControls(contrast: f32, brightness: f32, posterize: f32, gradient: __il::Gc<crate::UnityEngine::Gradient>, colorMapType: crate::GlobalNamespace::OVRPassthroughLayer_ColorMapEditorType);
            inst fn SetColorMapMonochromatic(values: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn SetStyleDirty();
            inst fn SyncToOverlay();
            inst fn Update();
            inst fn UpdateColorMapFromControls(forceUpdate: bool);
            inst fn UpdateSurfaceGeometryTransform(instanceHandle: u64, localToWorld: crate::UnityEngine::Matrix4x4);
            inst fn UpdateSurfaceGeometryTransforms();
            inst fn _ctor() = ".ctor";
            inst fn add_PassthroughLayerResumed(value: __il::Gc<crate::System::Action>);
            inst fn get_colorMapEditorType() -> crate::GlobalNamespace::OVRPassthroughLayer_ColorMapEditorType;
            inst fn get_edgeColor() -> crate::UnityEngine::Color;
            inst fn get_edgeRenderingEnabled() -> bool;
            inst fn get_overlayShape() -> crate::GlobalNamespace::OVROverlay_OverlayShape;
            inst fn get_textureOpacity() -> f32;
            inst fn remove_PassthroughLayerResumed(value: __il::Gc<crate::System::Action>);
            inst fn set_colorMapEditorType(value: crate::GlobalNamespace::OVRPassthroughLayer_ColorMapEditorType);
            inst fn set_edgeColor(value: crate::UnityEngine::Color);
            inst fn set_edgeRenderingEnabled(value: bool);
            inst fn set_textureOpacity(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_OVRPassthroughLayer+BCSStyleHandler")]
cordl_type! {
    #[il2cpp("", "OVRPassthroughLayer/BCSStyleHandler", feature = "OVRPassthroughLayer+BCSStyleHandler")]
    class OVRPassthroughLayer_BCSStyleHandler: crate::GlobalNamespace::OVRPassthroughLayer_BaseGeneratedStyleHandler {
        methods {
            ctor fn New(colorMapDataHandler: __il::ByRefMut<crate::System::Runtime::InteropServices::GCHandle>, colorMapData: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(9) fn Update(settings: crate::GlobalNamespace::OVRPassthroughLayer_Settings);
            inst fn _ctor(colorMapDataHandler: __il::ByRefMut<crate::System::Runtime::InteropServices::GCHandle>, colorMapData: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            virtual(8) fn get_MapSize() -> u32;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPassthroughLayer+BaseGeneratedStyleHandler")]
cordl_type! {
    #[il2cpp("", "OVRPassthroughLayer/BaseGeneratedStyleHandler", feature = "OVRPassthroughLayer+BaseGeneratedStyleHandler")]
    class OVRPassthroughLayer_BaseGeneratedStyleHandler: __il::Il2CppObject, contract = OVRPassthroughLayer_BaseGeneratedStyleHandler_Methods {
        implements {
            crate::GlobalNamespace::OVRPassthroughLayer_IStyleHandler,
        }
        fields {
            pub _colorMapDataHandle: crate::System::Runtime::InteropServices::GCHandle,
            pub _colorMapData: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(11) fn AllocateColorMapData(_cordl_size: u32);
            virtual(10) fn ApplyStyleSettings(style: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_InsightPassthroughStyle2>);
            inst fn Clear();
            static fn ComputeBrightnessContrastPosterizeMap(result: __il::Gc<__il::Il2CppArray<u8>>, brightness: f32, contrast: f32, posterize: f32);
            virtual(12) fn DeallocateColorMapData();
            ctor fn New(colorMapDataHandler: __il::ByRefMut<crate::System::Runtime::InteropServices::GCHandle>, colorMapData: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(9) fn Update(settings: crate::GlobalNamespace::OVRPassthroughLayer_Settings);
            inst fn WriteColorToColorMap(colorIndex: i32, color: __il::ByRefMut<crate::UnityEngine::Color>);
            inst fn WriteFloatToColorMap(index: i32, value: f32);
            inst fn _ctor(colorMapDataHandler: __il::ByRefMut<crate::System::Runtime::InteropServices::GCHandle>, colorMapData: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_IsValid() -> bool;
            abstract(8) fn get_MapSize() -> u32;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPassthroughLayer+ColorLutHandler")]
cordl_type! {
    #[il2cpp("", "OVRPassthroughLayer/ColorLutHandler", feature = "OVRPassthroughLayer+ColorLutHandler")]
    class OVRPassthroughLayer_ColorLutHandler: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::OVRPassthroughLayer_IStyleHandler,
        }
        fields {
            pub _currentFlipLutY: bool,
            pub _currentColorLutSourceTexture: __il::Gc<crate::UnityEngine::Texture2D>,
            pub _Lut_k__BackingField: __il::Gc<crate::GlobalNamespace::OVRPassthroughColorLut>,
            pub _Weight_k__BackingField: f32,
            pub _IsValid_k__BackingField: bool,
        }
        methods {
            virtual(8) fn ApplyStyleSettings(style: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_InsightPassthroughStyle2>);
            virtual(10) fn Clear();
            inst fn GetColorLutForTexture(newTexture: __il::Gc<crate::UnityEngine::Texture2D>, lut: __il::Gc<crate::GlobalNamespace::OVRPassthroughColorLut>, lastTexture: __il::ByRefMut<__il::Gc<crate::UnityEngine::Texture2D>>, flipY: bool) -> __il::Gc<crate::GlobalNamespace::OVRPassthroughColorLut>;
            ctor fn New();
            inst fn Update_OVRPassthroughColorLut_f32_1(lut: __il::Gc<crate::GlobalNamespace::OVRPassthroughColorLut>, weight: f32) = "Update";
            virtual(9) fn Update_OVRPassthroughLayer_Settings0(settings: crate::GlobalNamespace::OVRPassthroughLayer_Settings) = "Update";
            inst fn _ctor() = ".ctor";
            inst fn get_IsValid() -> bool;
            inst fn get_Lut() -> __il::Gc<crate::GlobalNamespace::OVRPassthroughColorLut>;
            inst fn get_Weight() -> f32;
            inst fn set_IsValid(value: bool);
            inst fn set_Lut(value: __il::Gc<crate::GlobalNamespace::OVRPassthroughColorLut>);
            inst fn set_Weight(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_OVRPassthroughLayer+ColorMapEditorType")]
cordl_type! {
    #[il2cpp("", "OVRPassthroughLayer/ColorMapEditorType")]
    enum OVRPassthroughLayer_ColorMapEditorType: i32 {
        None = 0i32,
        Controls = 1i32,
        Custom = 2i32,
        Grayscale = 3i32,
        ColorAdjustment = 4i32,
        ColorLut = 5i32,
        InterpolatedColorLut = 6i32,
        ;
        GrayscaleToColor = Controls,
    }
}
#[cfg(feature = "cordl_class_OVRPassthroughLayer+DeferredPassthroughMeshAddition")]
cordl_type! {
    #[il2cpp("", "OVRPassthroughLayer/DeferredPassthroughMeshAddition", feature = "OVRPassthroughLayer+DeferredPassthroughMeshAddition")]
    struct OVRPassthroughLayer_DeferredPassthroughMeshAddition {
        fields {
            pub gameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub updateTransform: bool,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPassthroughLayer+IStyleHandler")]
cordl_type! {
    #[il2cpp("", "OVRPassthroughLayer/IStyleHandler", feature = "OVRPassthroughLayer+IStyleHandler")]
    interface OVRPassthroughLayer_IStyleHandler, contract = OVRPassthroughLayer_IStyleHandler_Methods {
        methods {
            virtual(0) fn ApplyStyleSettings(style: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_InsightPassthroughStyle2>);
            virtual(3) fn Clear();
            virtual(1) fn Update(settings: crate::GlobalNamespace::OVRPassthroughLayer_Settings);
            virtual(2) fn get_IsValid() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPassthroughLayer+InterpolatedColorLutHandler")]
cordl_type! {
    #[il2cpp("", "OVRPassthroughLayer/InterpolatedColorLutHandler", feature = "OVRPassthroughLayer+InterpolatedColorLutHandler")]
    class OVRPassthroughLayer_InterpolatedColorLutHandler: crate::GlobalNamespace::OVRPassthroughLayer_ColorLutHandler {
        fields {
            pub _currentColorLutTargetTexture: __il::Gc<crate::UnityEngine::Texture2D>,
            pub _LutTarget_k__BackingField: __il::Gc<crate::GlobalNamespace::OVRPassthroughColorLut>,
        }
        methods {
            virtual(8) fn ApplyStyleSettings(style: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_InsightPassthroughStyle2>);
            virtual(10) fn Clear();
            ctor fn New();
            inst fn Update_OVRPassthroughColorLut_OVRPassthroughColorLut_f32_1(lutSource: __il::Gc<crate::GlobalNamespace::OVRPassthroughColorLut>, lutTarget: __il::Gc<crate::GlobalNamespace::OVRPassthroughColorLut>, weight: f32) = "Update";
            virtual(9) fn Update_OVRPassthroughLayer_Settings0(settings: crate::GlobalNamespace::OVRPassthroughLayer_Settings) = "Update";
            inst fn _ctor() = ".ctor";
            inst fn get_LutTarget() -> __il::Gc<crate::GlobalNamespace::OVRPassthroughColorLut>;
            inst fn set_LutTarget(value: __il::Gc<crate::GlobalNamespace::OVRPassthroughColorLut>);
        }
    }
}
#[cfg(feature = "cordl_class_OVRPassthroughLayer+MonoToMonoStyleHandler")]
cordl_type! {
    #[il2cpp("", "OVRPassthroughLayer/MonoToMonoStyleHandler", feature = "OVRPassthroughLayer+MonoToMonoStyleHandler")]
    class OVRPassthroughLayer_MonoToMonoStyleHandler: crate::GlobalNamespace::OVRPassthroughLayer_BaseGeneratedStyleHandler {
        methods {
            ctor fn New(colorMapDataHandler: __il::ByRefMut<crate::System::Runtime::InteropServices::GCHandle>, colorMapData: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn Update_Il2CppArray1(values: __il::Gc<__il::Il2CppArray<u8>>) = "Update";
            virtual(9) fn Update_OVRPassthroughLayer_Settings0(settings: crate::GlobalNamespace::OVRPassthroughLayer_Settings) = "Update";
            inst fn _ctor(colorMapDataHandler: __il::ByRefMut<crate::System::Runtime::InteropServices::GCHandle>, colorMapData: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            virtual(8) fn get_MapSize() -> u32;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPassthroughLayer+MonoToRgbaStyleHandler")]
cordl_type! {
    #[il2cpp("", "OVRPassthroughLayer/MonoToRgbaStyleHandler", feature = "OVRPassthroughLayer+MonoToRgbaStyleHandler")]
    class OVRPassthroughLayer_MonoToRgbaStyleHandler: crate::GlobalNamespace::OVRPassthroughLayer_BaseGeneratedStyleHandler {
        fields {
            pub _tmpColorMapData: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(11) fn AllocateColorMapData(_cordl_size: u32);
            virtual(12) fn DeallocateColorMapData();
            ctor fn New(colorMapDataHandler: __il::ByRefMut<crate::System::Runtime::InteropServices::GCHandle>, colorMapData: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn Update_Il2CppArray1(values: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>) = "Update";
            virtual(9) fn Update_OVRPassthroughLayer_Settings0(settings: crate::GlobalNamespace::OVRPassthroughLayer_Settings) = "Update";
            inst fn _ctor(colorMapDataHandler: __il::ByRefMut<crate::System::Runtime::InteropServices::GCHandle>, colorMapData: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            virtual(8) fn get_MapSize() -> u32;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPassthroughLayer+NoneStyleHandler")]
cordl_type! {
    #[il2cpp("", "OVRPassthroughLayer/NoneStyleHandler", feature = "OVRPassthroughLayer+NoneStyleHandler")]
    class OVRPassthroughLayer_NoneStyleHandler: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::OVRPassthroughLayer_IStyleHandler,
        }
        methods {
            inst fn ApplyStyleSettings(style: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_InsightPassthroughStyle2>);
            inst fn Clear();
            ctor fn New();
            inst fn Update(settings: crate::GlobalNamespace::OVRPassthroughLayer_Settings);
            inst fn _ctor() = ".ctor";
            inst fn get_IsValid() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPassthroughLayer+PassthroughMeshInstance")]
cordl_type! {
    #[il2cpp("", "OVRPassthroughLayer/PassthroughMeshInstance", feature = "OVRPassthroughLayer+PassthroughMeshInstance")]
    struct OVRPassthroughLayer_PassthroughMeshInstance {
        fields {
            pub meshHandle: u64,
            pub instanceHandle: u64,
            pub updateTransform: bool,
            pub localToWorld: crate::UnityEngine::Matrix4x4,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPassthroughLayer+ProjectionSurfaceType")]
cordl_type! {
    #[il2cpp("", "OVRPassthroughLayer/ProjectionSurfaceType")]
    enum OVRPassthroughLayer_ProjectionSurfaceType: i32 {
        Reconstructed = 0i32,
        UserDefined = 1i32,
    }
}
#[cfg(feature = "cordl_class_OVRPassthroughLayer+SerializedSurfaceGeometry")]
cordl_type! {
    #[il2cpp("", "OVRPassthroughLayer/SerializedSurfaceGeometry", feature = "OVRPassthroughLayer+SerializedSurfaceGeometry")]
    struct OVRPassthroughLayer_SerializedSurfaceGeometry {
        fields {
            pub meshFilter: __il::Gc<crate::UnityEngine::MeshFilter>,
            pub updateTransform: bool,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPassthroughLayer+Settings")]
cordl_type! {
    #[il2cpp("", "OVRPassthroughLayer/Settings", feature = "OVRPassthroughLayer+Settings")]
    struct OVRPassthroughLayer_Settings {
        fields {
            pub colorLutTargetTexture: __il::Gc<crate::UnityEngine::Texture2D>,
            pub colorLutSourceTexture: __il::Gc<crate::UnityEngine::Texture2D>,
            pub saturation: f32,
            pub posterize: f32,
            pub brightness: f32,
            pub contrast: f32,
            pub gradient: __il::Gc<crate::UnityEngine::Gradient>,
            pub lutWeight: f32,
            pub flipLutY: bool,
        }
        methods {
            inst fn _ctor(colorLutTargetTexture: __il::Gc<crate::UnityEngine::Texture2D>, colorLutSourceTexture: __il::Gc<crate::UnityEngine::Texture2D>, saturation: f32, posterize: f32, brightness: f32, contrast: f32, gradient: __il::Gc<crate::UnityEngine::Gradient>, lutWeight: f32, flipLutY: bool) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRPassthroughLayer+StylesHandler")]
cordl_type! {
    #[il2cpp("", "OVRPassthroughLayer/StylesHandler", feature = "OVRPassthroughLayer+StylesHandler")]
    class OVRPassthroughLayer_StylesHandler: __il::Il2CppObject {
        fields {
            pub _noneHandler: __il::Gc<crate::GlobalNamespace::OVRPassthroughLayer_NoneStyleHandler>,
            pub _lutHandler: __il::Gc<crate::GlobalNamespace::OVRPassthroughLayer_ColorLutHandler>,
            pub _interpolatedLutHandler: __il::Gc<crate::GlobalNamespace::OVRPassthroughLayer_InterpolatedColorLutHandler>,
            pub _monoToRgbaHandler: __il::Gc<crate::GlobalNamespace::OVRPassthroughLayer_MonoToRgbaStyleHandler>,
            pub _monoToMonoHandler: __il::Gc<crate::GlobalNamespace::OVRPassthroughLayer_MonoToMonoStyleHandler>,
            pub _bcsHandler: __il::Gc<crate::GlobalNamespace::OVRPassthroughLayer_BCSStyleHandler>,
            pub _colorMapDataHandle: crate::System::Runtime::InteropServices::GCHandle,
            pub _colorMapData: __il::Gc<__il::Il2CppArray<u8>>,
            pub CurrentStyleHandler: __il::Gc<crate::GlobalNamespace::OVRPassthroughLayer_IStyleHandler>,
        }
        methods {
            inst fn GetStyleHandler(_cordl_type: crate::GlobalNamespace::OVRPlugin_InsightPassthroughColorMapType) -> __il::Gc<crate::GlobalNamespace::OVRPassthroughLayer_IStyleHandler>;
            ctor fn New();
            inst fn SetColorLutHandler(lut: __il::Gc<crate::GlobalNamespace::OVRPassthroughColorLut>, weight: f32);
            inst fn SetInterpolatedColorLutHandler(lutSource: __il::Gc<crate::GlobalNamespace::OVRPassthroughColorLut>, lutTarget: __il::Gc<crate::GlobalNamespace::OVRPassthroughColorLut>, weight: f32);
            inst fn SetMonoToMonoHandler(values: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn SetMonoToRgbaHandler(values: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>);
            inst fn SetStyleHandler(_cordl_type: crate::GlobalNamespace::OVRPlugin_InsightPassthroughColorMapType);
            inst fn _ctor() = ".ctor";
        }
    }
}
