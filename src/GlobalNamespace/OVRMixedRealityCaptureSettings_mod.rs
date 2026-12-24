use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRMixedRealityCaptureSettings")]
cordl_type! {
    #[il2cpp("", "OVRMixedRealityCaptureSettings", feature = "OVRMixedRealityCaptureSettings")]
    class OVRMixedRealityCaptureSettings: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        implements {
            crate::GlobalNamespace::OVRMixedRealityCaptureConfiguration,
        }
        fields {
            pub enableMixedReality: bool,
            pub extraHiddenLayers: crate::UnityEngine::LayerMask,
            pub extraVisibleLayers: crate::UnityEngine::LayerMask,
            pub dynamicCullingMask: bool,
            pub compositionMethod: crate::GlobalNamespace::OVRManager_CompositionMethod,
            pub externalCompositionBackdropColorRift: crate::UnityEngine::Color,
            pub externalCompositionBackdropColorQuest: crate::UnityEngine::Color,
            pub capturingCameraDevice: crate::GlobalNamespace::OVRManager_CameraDevice,
            pub flipCameraFrameHorizontally: bool,
            pub flipCameraFrameVertically: bool,
            pub handPoseStateLatency: f32,
            pub sandwichCompositionRenderLatency: f32,
            pub sandwichCompositionBufferedFrames: i32,
            pub chromaKeyColor: crate::UnityEngine::Color,
            pub chromaKeySimilarity: f32,
            pub chromaKeySmoothRange: f32,
            pub chromaKeySpillRange: f32,
            pub useDynamicLighting: bool,
            pub depthQuality: crate::GlobalNamespace::OVRManager_DepthQuality,
            pub dynamicLightingSmoothFactor: f32,
            pub dynamicLightingDepthVariationClampingValue: f32,
            pub virtualGreenScreenType: crate::GlobalNamespace::OVRManager_VirtualGreenScreenType,
            pub virtualGreenScreenTopY: f32,
            pub virtualGreenScreenBottomY: f32,
            pub virtualGreenScreenApplyDepthCulling: bool,
            pub virtualGreenScreenDepthTolerance: f32,
            pub mrcActivationMode: crate::GlobalNamespace::OVRManager_MrcActivationMode,
            pub _OVRMixedRealityCaptureConfiguration_instantiateMixedRealityCameraGameObject_k__BackingField: __il::Gc<crate::GlobalNamespace::OVRManager_InstantiateMrcCameraDelegate>,
        }
        methods {
            ctor fn New();
            inst fn OVRMixedRealityCaptureConfiguration_get_capturingCameraDevice() -> crate::GlobalNamespace::OVRManager_CameraDevice = "OVRMixedRealityCaptureConfiguration.get_capturingCameraDevice";
            inst fn OVRMixedRealityCaptureConfiguration_get_chromaKeyColor() -> crate::UnityEngine::Color = "OVRMixedRealityCaptureConfiguration.get_chromaKeyColor";
            inst fn OVRMixedRealityCaptureConfiguration_get_chromaKeySimilarity() -> f32 = "OVRMixedRealityCaptureConfiguration.get_chromaKeySimilarity";
            inst fn OVRMixedRealityCaptureConfiguration_get_chromaKeySmoothRange() -> f32 = "OVRMixedRealityCaptureConfiguration.get_chromaKeySmoothRange";
            inst fn OVRMixedRealityCaptureConfiguration_get_chromaKeySpillRange() -> f32 = "OVRMixedRealityCaptureConfiguration.get_chromaKeySpillRange";
            inst fn OVRMixedRealityCaptureConfiguration_get_compositionMethod() -> crate::GlobalNamespace::OVRManager_CompositionMethod = "OVRMixedRealityCaptureConfiguration.get_compositionMethod";
            inst fn OVRMixedRealityCaptureConfiguration_get_depthQuality() -> crate::GlobalNamespace::OVRManager_DepthQuality = "OVRMixedRealityCaptureConfiguration.get_depthQuality";
            inst fn OVRMixedRealityCaptureConfiguration_get_dynamicCullingMask() -> bool = "OVRMixedRealityCaptureConfiguration.get_dynamicCullingMask";
            inst fn OVRMixedRealityCaptureConfiguration_get_dynamicLightingDepthVariationClampingValue() -> f32 = "OVRMixedRealityCaptureConfiguration.get_dynamicLightingDepthVariationClampingValue";
            inst fn OVRMixedRealityCaptureConfiguration_get_dynamicLightingSmoothFactor() -> f32 = "OVRMixedRealityCaptureConfiguration.get_dynamicLightingSmoothFactor";
            inst fn OVRMixedRealityCaptureConfiguration_get_enableMixedReality() -> bool = "OVRMixedRealityCaptureConfiguration.get_enableMixedReality";
            inst fn OVRMixedRealityCaptureConfiguration_get_externalCompositionBackdropColorQuest() -> crate::UnityEngine::Color = "OVRMixedRealityCaptureConfiguration.get_externalCompositionBackdropColorQuest";
            inst fn OVRMixedRealityCaptureConfiguration_get_externalCompositionBackdropColorRift() -> crate::UnityEngine::Color = "OVRMixedRealityCaptureConfiguration.get_externalCompositionBackdropColorRift";
            inst fn OVRMixedRealityCaptureConfiguration_get_extraHiddenLayers() -> crate::UnityEngine::LayerMask = "OVRMixedRealityCaptureConfiguration.get_extraHiddenLayers";
            inst fn OVRMixedRealityCaptureConfiguration_get_extraVisibleLayers() -> crate::UnityEngine::LayerMask = "OVRMixedRealityCaptureConfiguration.get_extraVisibleLayers";
            inst fn OVRMixedRealityCaptureConfiguration_get_flipCameraFrameHorizontally() -> bool = "OVRMixedRealityCaptureConfiguration.get_flipCameraFrameHorizontally";
            inst fn OVRMixedRealityCaptureConfiguration_get_flipCameraFrameVertically() -> bool = "OVRMixedRealityCaptureConfiguration.get_flipCameraFrameVertically";
            inst fn OVRMixedRealityCaptureConfiguration_get_handPoseStateLatency() -> f32 = "OVRMixedRealityCaptureConfiguration.get_handPoseStateLatency";
            inst fn OVRMixedRealityCaptureConfiguration_get_instantiateMixedRealityCameraGameObject() -> __il::Gc<crate::GlobalNamespace::OVRManager_InstantiateMrcCameraDelegate> = "OVRMixedRealityCaptureConfiguration.get_instantiateMixedRealityCameraGameObject";
            inst fn OVRMixedRealityCaptureConfiguration_get_mrcActivationMode() -> crate::GlobalNamespace::OVRManager_MrcActivationMode = "OVRMixedRealityCaptureConfiguration.get_mrcActivationMode";
            inst fn OVRMixedRealityCaptureConfiguration_get_sandwichCompositionBufferedFrames() -> i32 = "OVRMixedRealityCaptureConfiguration.get_sandwichCompositionBufferedFrames";
            inst fn OVRMixedRealityCaptureConfiguration_get_sandwichCompositionRenderLatency() -> f32 = "OVRMixedRealityCaptureConfiguration.get_sandwichCompositionRenderLatency";
            inst fn OVRMixedRealityCaptureConfiguration_get_useDynamicLighting() -> bool = "OVRMixedRealityCaptureConfiguration.get_useDynamicLighting";
            inst fn OVRMixedRealityCaptureConfiguration_get_virtualGreenScreenApplyDepthCulling() -> bool = "OVRMixedRealityCaptureConfiguration.get_virtualGreenScreenApplyDepthCulling";
            inst fn OVRMixedRealityCaptureConfiguration_get_virtualGreenScreenBottomY() -> f32 = "OVRMixedRealityCaptureConfiguration.get_virtualGreenScreenBottomY";
            inst fn OVRMixedRealityCaptureConfiguration_get_virtualGreenScreenDepthTolerance() -> f32 = "OVRMixedRealityCaptureConfiguration.get_virtualGreenScreenDepthTolerance";
            inst fn OVRMixedRealityCaptureConfiguration_get_virtualGreenScreenTopY() -> f32 = "OVRMixedRealityCaptureConfiguration.get_virtualGreenScreenTopY";
            inst fn OVRMixedRealityCaptureConfiguration_get_virtualGreenScreenType() -> crate::GlobalNamespace::OVRManager_VirtualGreenScreenType = "OVRMixedRealityCaptureConfiguration.get_virtualGreenScreenType";
            inst fn OVRMixedRealityCaptureConfiguration_set_capturingCameraDevice(value: crate::GlobalNamespace::OVRManager_CameraDevice) = "OVRMixedRealityCaptureConfiguration.set_capturingCameraDevice";
            inst fn OVRMixedRealityCaptureConfiguration_set_chromaKeyColor(value: crate::UnityEngine::Color) = "OVRMixedRealityCaptureConfiguration.set_chromaKeyColor";
            inst fn OVRMixedRealityCaptureConfiguration_set_chromaKeySimilarity(value: f32) = "OVRMixedRealityCaptureConfiguration.set_chromaKeySimilarity";
            inst fn OVRMixedRealityCaptureConfiguration_set_chromaKeySmoothRange(value: f32) = "OVRMixedRealityCaptureConfiguration.set_chromaKeySmoothRange";
            inst fn OVRMixedRealityCaptureConfiguration_set_chromaKeySpillRange(value: f32) = "OVRMixedRealityCaptureConfiguration.set_chromaKeySpillRange";
            inst fn OVRMixedRealityCaptureConfiguration_set_compositionMethod(value: crate::GlobalNamespace::OVRManager_CompositionMethod) = "OVRMixedRealityCaptureConfiguration.set_compositionMethod";
            inst fn OVRMixedRealityCaptureConfiguration_set_depthQuality(value: crate::GlobalNamespace::OVRManager_DepthQuality) = "OVRMixedRealityCaptureConfiguration.set_depthQuality";
            inst fn OVRMixedRealityCaptureConfiguration_set_dynamicCullingMask(value: bool) = "OVRMixedRealityCaptureConfiguration.set_dynamicCullingMask";
            inst fn OVRMixedRealityCaptureConfiguration_set_dynamicLightingDepthVariationClampingValue(value: f32) = "OVRMixedRealityCaptureConfiguration.set_dynamicLightingDepthVariationClampingValue";
            inst fn OVRMixedRealityCaptureConfiguration_set_dynamicLightingSmoothFactor(value: f32) = "OVRMixedRealityCaptureConfiguration.set_dynamicLightingSmoothFactor";
            inst fn OVRMixedRealityCaptureConfiguration_set_enableMixedReality(value: bool) = "OVRMixedRealityCaptureConfiguration.set_enableMixedReality";
            inst fn OVRMixedRealityCaptureConfiguration_set_externalCompositionBackdropColorQuest(value: crate::UnityEngine::Color) = "OVRMixedRealityCaptureConfiguration.set_externalCompositionBackdropColorQuest";
            inst fn OVRMixedRealityCaptureConfiguration_set_externalCompositionBackdropColorRift(value: crate::UnityEngine::Color) = "OVRMixedRealityCaptureConfiguration.set_externalCompositionBackdropColorRift";
            inst fn OVRMixedRealityCaptureConfiguration_set_extraHiddenLayers(value: crate::UnityEngine::LayerMask) = "OVRMixedRealityCaptureConfiguration.set_extraHiddenLayers";
            inst fn OVRMixedRealityCaptureConfiguration_set_extraVisibleLayers(value: crate::UnityEngine::LayerMask) = "OVRMixedRealityCaptureConfiguration.set_extraVisibleLayers";
            inst fn OVRMixedRealityCaptureConfiguration_set_flipCameraFrameHorizontally(value: bool) = "OVRMixedRealityCaptureConfiguration.set_flipCameraFrameHorizontally";
            inst fn OVRMixedRealityCaptureConfiguration_set_flipCameraFrameVertically(value: bool) = "OVRMixedRealityCaptureConfiguration.set_flipCameraFrameVertically";
            inst fn OVRMixedRealityCaptureConfiguration_set_handPoseStateLatency(value: f32) = "OVRMixedRealityCaptureConfiguration.set_handPoseStateLatency";
            inst fn OVRMixedRealityCaptureConfiguration_set_instantiateMixedRealityCameraGameObject(value: __il::Gc<crate::GlobalNamespace::OVRManager_InstantiateMrcCameraDelegate>) = "OVRMixedRealityCaptureConfiguration.set_instantiateMixedRealityCameraGameObject";
            inst fn OVRMixedRealityCaptureConfiguration_set_mrcActivationMode(value: crate::GlobalNamespace::OVRManager_MrcActivationMode) = "OVRMixedRealityCaptureConfiguration.set_mrcActivationMode";
            inst fn OVRMixedRealityCaptureConfiguration_set_sandwichCompositionBufferedFrames(value: i32) = "OVRMixedRealityCaptureConfiguration.set_sandwichCompositionBufferedFrames";
            inst fn OVRMixedRealityCaptureConfiguration_set_sandwichCompositionRenderLatency(value: f32) = "OVRMixedRealityCaptureConfiguration.set_sandwichCompositionRenderLatency";
            inst fn OVRMixedRealityCaptureConfiguration_set_useDynamicLighting(value: bool) = "OVRMixedRealityCaptureConfiguration.set_useDynamicLighting";
            inst fn OVRMixedRealityCaptureConfiguration_set_virtualGreenScreenApplyDepthCulling(value: bool) = "OVRMixedRealityCaptureConfiguration.set_virtualGreenScreenApplyDepthCulling";
            inst fn OVRMixedRealityCaptureConfiguration_set_virtualGreenScreenBottomY(value: f32) = "OVRMixedRealityCaptureConfiguration.set_virtualGreenScreenBottomY";
            inst fn OVRMixedRealityCaptureConfiguration_set_virtualGreenScreenDepthTolerance(value: f32) = "OVRMixedRealityCaptureConfiguration.set_virtualGreenScreenDepthTolerance";
            inst fn OVRMixedRealityCaptureConfiguration_set_virtualGreenScreenTopY(value: f32) = "OVRMixedRealityCaptureConfiguration.set_virtualGreenScreenTopY";
            inst fn OVRMixedRealityCaptureConfiguration_set_virtualGreenScreenType(value: crate::GlobalNamespace::OVRManager_VirtualGreenScreenType) = "OVRMixedRealityCaptureConfiguration.set_virtualGreenScreenType";
            inst fn _ctor() = ".ctor";
        }
    }
}
