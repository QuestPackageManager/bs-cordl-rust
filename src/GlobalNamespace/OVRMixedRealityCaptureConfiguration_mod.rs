use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRMixedRealityCaptureConfiguration")]
cordl_type! {
    #[il2cpp("", "OVRMixedRealityCaptureConfiguration", feature = "OVRMixedRealityCaptureConfiguration")]
    interface OVRMixedRealityCaptureConfiguration, contract = OVRMixedRealityCaptureConfiguration_Methods {
        methods {
            virtual(14) fn get_capturingCameraDevice() -> crate::GlobalNamespace::OVRManager_CameraDevice;
            virtual(26) fn get_chromaKeyColor() -> crate::UnityEngine::Color;
            virtual(28) fn get_chromaKeySimilarity() -> f32;
            virtual(30) fn get_chromaKeySmoothRange() -> f32;
            virtual(32) fn get_chromaKeySpillRange() -> f32;
            virtual(8) fn get_compositionMethod() -> crate::GlobalNamespace::OVRManager_CompositionMethod;
            virtual(36) fn get_depthQuality() -> crate::GlobalNamespace::OVRManager_DepthQuality;
            virtual(6) fn get_dynamicCullingMask() -> bool;
            virtual(40) fn get_dynamicLightingDepthVariationClampingValue() -> f32;
            virtual(38) fn get_dynamicLightingSmoothFactor() -> f32;
            virtual(0) fn get_enableMixedReality() -> bool;
            virtual(12) fn get_externalCompositionBackdropColorQuest() -> crate::UnityEngine::Color;
            virtual(10) fn get_externalCompositionBackdropColorRift() -> crate::UnityEngine::Color;
            virtual(2) fn get_extraHiddenLayers() -> crate::UnityEngine::LayerMask;
            virtual(4) fn get_extraVisibleLayers() -> crate::UnityEngine::LayerMask;
            virtual(16) fn get_flipCameraFrameHorizontally() -> bool;
            virtual(18) fn get_flipCameraFrameVertically() -> bool;
            virtual(20) fn get_handPoseStateLatency() -> f32;
            virtual(54) fn get_instantiateMixedRealityCameraGameObject() -> __il::Gc<crate::GlobalNamespace::OVRManager_InstantiateMrcCameraDelegate>;
            virtual(52) fn get_mrcActivationMode() -> crate::GlobalNamespace::OVRManager_MrcActivationMode;
            virtual(24) fn get_sandwichCompositionBufferedFrames() -> i32;
            virtual(22) fn get_sandwichCompositionRenderLatency() -> f32;
            virtual(34) fn get_useDynamicLighting() -> bool;
            virtual(48) fn get_virtualGreenScreenApplyDepthCulling() -> bool;
            virtual(46) fn get_virtualGreenScreenBottomY() -> f32;
            virtual(50) fn get_virtualGreenScreenDepthTolerance() -> f32;
            virtual(44) fn get_virtualGreenScreenTopY() -> f32;
            virtual(42) fn get_virtualGreenScreenType() -> crate::GlobalNamespace::OVRManager_VirtualGreenScreenType;
            virtual(15) fn set_capturingCameraDevice(value: crate::GlobalNamespace::OVRManager_CameraDevice);
            virtual(27) fn set_chromaKeyColor(value: crate::UnityEngine::Color);
            virtual(29) fn set_chromaKeySimilarity(value: f32);
            virtual(31) fn set_chromaKeySmoothRange(value: f32);
            virtual(33) fn set_chromaKeySpillRange(value: f32);
            virtual(9) fn set_compositionMethod(value: crate::GlobalNamespace::OVRManager_CompositionMethod);
            virtual(37) fn set_depthQuality(value: crate::GlobalNamespace::OVRManager_DepthQuality);
            virtual(7) fn set_dynamicCullingMask(value: bool);
            virtual(41) fn set_dynamicLightingDepthVariationClampingValue(value: f32);
            virtual(39) fn set_dynamicLightingSmoothFactor(value: f32);
            virtual(1) fn set_enableMixedReality(value: bool);
            virtual(13) fn set_externalCompositionBackdropColorQuest(value: crate::UnityEngine::Color);
            virtual(11) fn set_externalCompositionBackdropColorRift(value: crate::UnityEngine::Color);
            virtual(3) fn set_extraHiddenLayers(value: crate::UnityEngine::LayerMask);
            virtual(5) fn set_extraVisibleLayers(value: crate::UnityEngine::LayerMask);
            virtual(17) fn set_flipCameraFrameHorizontally(value: bool);
            virtual(19) fn set_flipCameraFrameVertically(value: bool);
            virtual(21) fn set_handPoseStateLatency(value: f32);
            virtual(55) fn set_instantiateMixedRealityCameraGameObject(value: __il::Gc<crate::GlobalNamespace::OVRManager_InstantiateMrcCameraDelegate>);
            virtual(53) fn set_mrcActivationMode(value: crate::GlobalNamespace::OVRManager_MrcActivationMode);
            virtual(25) fn set_sandwichCompositionBufferedFrames(value: i32);
            virtual(23) fn set_sandwichCompositionRenderLatency(value: f32);
            virtual(35) fn set_useDynamicLighting(value: bool);
            virtual(49) fn set_virtualGreenScreenApplyDepthCulling(value: bool);
            virtual(47) fn set_virtualGreenScreenBottomY(value: f32);
            virtual(51) fn set_virtualGreenScreenDepthTolerance(value: f32);
            virtual(45) fn set_virtualGreenScreenTopY(value: f32);
            virtual(43) fn set_virtualGreenScreenType(value: crate::GlobalNamespace::OVRManager_VirtualGreenScreenType);
        }
    }
}
