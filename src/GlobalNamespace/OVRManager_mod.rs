use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRManager")]
cordl_type! {
    #[il2cpp("", "OVRManager", feature = "OVRManager")]
    class OVRManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::OVRMixedRealityCaptureConfiguration,
        }
        fields {
            pub disabledCameras: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Camera>>>,
            pub useRecommendedMSAALevel: bool,
            pub _monoscopic: bool,
            pub _sharpenType: crate::GlobalNamespace::OVRPlugin_LayerSharpenType,
            pub _colorGamut: crate::GlobalNamespace::OVRManager_ColorSpace,
            pub _enableDynamicResolution: bool,
            pub minDynamicResolutionScale: f32,
            pub maxDynamicResolutionScale: f32,
            pub quest2MinDynamicResolutionScale: f32,
            pub quest2MaxDynamicResolutionScale: f32,
            pub quest3MinDynamicResolutionScale: f32,
            pub quest3MaxDynamicResolutionScale: f32,
            pub minRenderScale: f32,
            pub maxRenderScale: f32,
            pub _headPoseRelativeOffsetRotation: crate::UnityEngine::Vector3,
            pub _headPoseRelativeOffsetTranslation: crate::UnityEngine::Vector3,
            pub profilerTcpPort: i32,
            pub expandMixedRealityCapturePropertySheet: bool,
            pub enableMixedReality: bool,
            pub compositionMethod: crate::GlobalNamespace::OVRManager_CompositionMethod,
            pub extraHiddenLayers: crate::UnityEngine::LayerMask,
            pub extraVisibleLayers: crate::UnityEngine::LayerMask,
            pub dynamicCullingMask: bool,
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
            pub instantiateMixedRealityCameraGameObject: __il::Gc<crate::GlobalNamespace::OVRManager_InstantiateMrcCameraDelegate>,
            pub launchSimultaneousHandsControllersOnStartup: bool,
            pub isInsightPassthroughEnabled: bool,
            pub shouldBoundaryVisibilityBeSuppressed: bool,
            pub _isBoundaryVisibilitySuppressed_k__BackingField: bool,
            pub _updateBoundaryLogOnce: bool,
            pub requestBodyTrackingPermissionOnStartup: bool,
            pub requestFaceTrackingPermissionOnStartup: bool,
            pub requestEyeTrackingPermissionOnStartup: bool,
            pub requestScenePermissionOnStartup: bool,
            pub requestRecordAudioPermissionOnStartup: bool,
            pub _localDimming: bool,
            pub _trackingOriginType: crate::GlobalNamespace::OVRManager_TrackingOrigin,
            pub usePositionTracking: bool,
            pub useRotationTracking: bool,
            pub useIPDInPositionTracking: bool,
            pub resetTrackerOnLoad: bool,
            pub AllowRecenter: bool,
            pub LateControllerUpdate: bool,
            pub LateLatching: bool,
            pub controllerDrivenHandPosesType: crate::GlobalNamespace::OVRManager_ControllerDrivenHandPosesType,
            pub SimultaneousHandsAndControllersEnabled: bool,
            pub _readOnlyWideMotionModeHandPosesEnabled: bool,
            pub wideMotionModeHandPosesEnabled: bool,
            pub _isSupportedPlatform_k__BackingField: bool,
            pub eventListeners: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::GlobalNamespace::OVRManager_EventListener>>>,
            pub dynamicResolutionVersion: i32,
        }
        consts {
            _pixelStepPerFrame: i32 = 32i32;
        }
        types {
            #[cfg(feature = "OVRManager+CameraDevice")]
            pub CameraDevice = crate::GlobalNamespace::OVRManager_CameraDevice;
            #[cfg(feature = "OVRManager+ColorSpace")]
            pub ColorSpace = crate::GlobalNamespace::OVRManager_ColorSpace;
            #[cfg(feature = "OVRManager+CompositionMethod")]
            pub CompositionMethod = crate::GlobalNamespace::OVRManager_CompositionMethod;
            #[cfg(feature = "OVRManager+ControllerDrivenHandPosesType")]
            pub ControllerDrivenHandPosesType = crate::GlobalNamespace::OVRManager_ControllerDrivenHandPosesType;
            #[cfg(feature = "OVRManager+DepthQuality")]
            pub DepthQuality = crate::GlobalNamespace::OVRManager_DepthQuality;
            #[cfg(feature = "OVRManager+EventListener")]
            EventListener = crate::GlobalNamespace::OVRManager_EventListener;
            #[cfg(feature = "OVRManager+EyeTextureFormat")]
            pub EyeTextureFormat = crate::GlobalNamespace::OVRManager_EyeTextureFormat;
            #[cfg(feature = "OVRManager+FixedFoveatedRenderingLevel")]
            pub FixedFoveatedRenderingLevel = crate::GlobalNamespace::OVRManager_FixedFoveatedRenderingLevel;
            #[cfg(feature = "OVRManager+FoveatedRenderingLevel")]
            pub FoveatedRenderingLevel = crate::GlobalNamespace::OVRManager_FoveatedRenderingLevel;
            #[cfg(feature = "OVRManager+InstantiateMrcCameraDelegate")]
            pub InstantiateMrcCameraDelegate = crate::GlobalNamespace::OVRManager_InstantiateMrcCameraDelegate;
            #[cfg(feature = "OVRManager+MrcActivationMode")]
            pub MrcActivationMode = crate::GlobalNamespace::OVRManager_MrcActivationMode;
            #[cfg(feature = "OVRManager+MrcCameraType")]
            pub MrcCameraType = crate::GlobalNamespace::OVRManager_MrcCameraType;
            #[cfg(feature = "OVRManager+Observable_1")]
            pub Observable_1<T> = crate::GlobalNamespace::OVRManager_Observable_1<T>;
            #[cfg(feature = "OVRManager+PassthroughCapabilities")]
            pub PassthroughCapabilities = crate::GlobalNamespace::OVRManager_PassthroughCapabilities;
            #[cfg(feature = "OVRManager+PassthroughInitializationState")]
            pub PassthroughInitializationState = crate::GlobalNamespace::OVRManager_PassthroughInitializationState;
            #[cfg(feature = "OVRManager+ProcessorPerformanceLevel")]
            pub ProcessorPerformanceLevel = crate::GlobalNamespace::OVRManager_ProcessorPerformanceLevel;
            #[cfg(feature = "OVRManager+SystemHeadsetTheme")]
            pub SystemHeadsetTheme = crate::GlobalNamespace::OVRManager_SystemHeadsetTheme;
            #[cfg(feature = "OVRManager+SystemHeadsetType")]
            pub SystemHeadsetType = crate::GlobalNamespace::OVRManager_SystemHeadsetType;
            #[cfg(feature = "OVRManager+TiledMultiResLevel")]
            pub TiledMultiResLevel = crate::GlobalNamespace::OVRManager_TiledMultiResLevel;
            #[cfg(feature = "OVRManager+TrackingOrigin")]
            pub TrackingOrigin = crate::GlobalNamespace::OVRManager_TrackingOrigin;
            #[cfg(feature = "OVRManager+VirtualGreenScreenType")]
            pub VirtualGreenScreenType = crate::GlobalNamespace::OVRManager_VirtualGreenScreenType;
            #[cfg(feature = "OVRManager+XRDevice")]
            pub XRDevice = crate::GlobalNamespace::OVRManager_XRDevice;
            #[cfg(feature = "OVRManager+XrApi")]
            pub XrApi = crate::GlobalNamespace::OVRManager_XrApi;
        }
        methods {
            inst fn Awake();
            static fn CreateMixedRealityCaptureConfigurationFileFromCmd() -> bool;
            inst fn DeregisterEventListener(listener: __il::Gc<crate::GlobalNamespace::OVRManager_EventListener>);
            static fn FindMainCamera() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn FixedUpdate();
            static fn GetCurrentDisplaySubsystem() -> __il::Gc<__il::Il2CppObject>;
            static fn GetCurrentDisplaySubsystemDescriptor() -> __il::Gc<crate::UnityEngine::XR::XRDisplaySubsystemDescriptor>;
            static fn GetCurrentInputSubsystem() -> __il::Gc<crate::UnityEngine::XR::XRInputSubsystem>;
            static fn GetDynamicFoveatedRenderingEnabled() -> bool;
            static fn GetEyeTrackedFoveatedRenderingEnabled() -> bool;
            static fn GetEyeTrackedFoveatedRenderingSupported() -> bool;
            static fn GetFixedFoveatedRenderingSupported() -> bool;
            static fn GetFoveatedRenderingLevel() -> crate::GlobalNamespace::OVRManager_FoveatedRenderingLevel;
            static fn GetOpenVRControllerOffset(hand: crate::UnityEngine::XR::XRNode) -> crate::GlobalNamespace::OVRPose;
            static fn GetPassthroughCapabilities() -> __il::Gc<crate::GlobalNamespace::OVRManager_PassthroughCapabilities>;
            static fn GetSpaceWarp() -> bool;
            static fn GetSystemHeadsetTheme() -> crate::GlobalNamespace::OVRManager_SystemHeadsetTheme;
            static fn HasInsightPassthroughInitFailed() -> bool;
            inst fn InitOVRManager();
            inst fn InitPermissionRequest();
            inst fn Initialize();
            inst fn InitializeBoundary();
            static fn InitializeInsightPassthrough() -> bool;
            static fn IsAdaptiveResSupportedByEngine() -> bool;
            static fn IsInsightPassthroughInitPending() -> bool;
            static fn IsInsightPassthroughInitialized() -> bool;
            static fn IsInsightPassthroughSupported() -> bool;
            static fn IsMultimodalHandsControllersSupported() -> bool;
            static fn IsOpenXRLoaderActive() -> bool;
            static fn IsPassthroughRecommended() -> bool;
            static fn IsUnityAlphaOrBetaVersion() -> bool;
            inst fn LateUpdate();
            static fn LoadMixedRealityCaptureConfigurationFileFromCmd() -> bool;
            static fn MixedRealityEnabledFromCmd() -> bool;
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
            inst fn OnApplicationFocus(focus: bool);
            inst fn OnApplicationPause(pause: bool);
            inst fn OnApplicationQuit();
            inst fn OnDestroy();
            inst fn OnDisable();
            static fn OnPermissionGranted(permissionId: __il::Gc<__il::Il2CppString>);
            static fn PassthroughInitializedOrPending(state: crate::GlobalNamespace::OVRManager_PassthroughInitializationState) -> bool;
            static fn PlatformUIConfirmQuit();
            static fn PrepareCameraForSpaceWarp(camera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn RegisterEventListener(listener: __il::Gc<crate::GlobalNamespace::OVRManager_EventListener>);
            inst fn Reset();
            inst fn ReturnToLauncher();
            static fn SetAppSpacePosition(x: f32, y: f32, z: f32);
            static fn SetAppSpaceRotation(x: f32, y: f32, z: f32, w: f32);
            static fn SetColorScaleAndOffset(colorScale: crate::UnityEngine::Vector4, colorOffset: crate::UnityEngine::Vector4, applyToAllLayers: bool);
            static fn SetColorScaleAndOffset_Internal(colorScale: crate::UnityEngine::Vector4, colorOffset: crate::UnityEngine::Vector4, applyToAllLayers: bool) -> bool;
            inst fn SetCurrentXRDevice();
            static fn SetDynamicFoveatedRenderingEnabled(enabled: bool);
            static fn SetEyeTrackedFoveatedRenderingEnabled(enabled: bool);
            static fn SetFoveatedRenderingLevel(level: crate::GlobalNamespace::OVRManager_FoveatedRenderingLevel);
            static fn SetOpenVRLocalPose(leftPos: crate::UnityEngine::Vector3, rightPos: crate::UnityEngine::Vector3, leftRot: crate::UnityEngine::Quaternion, rightRot: crate::UnityEngine::Quaternion);
            static fn SetSpaceWarp(enabled: bool);
            static fn SetSpaceWarp_Internal(enabled: bool);
            static fn ShutdownInsightPassthrough();
            static fn StaticInitializeMixedRealityCapture(configuration: __il::Gc<crate::GlobalNamespace::OVRMixedRealityCaptureConfiguration>);
            static fn StaticShutdownMixedRealityCapture(configuration: __il::Gc<crate::GlobalNamespace::OVRMixedRealityCaptureConfiguration>);
            static fn StaticUpdateMixedRealityCapture(configuration: __il::Gc<crate::GlobalNamespace::OVRMixedRealityCaptureConfiguration>, gameObject: __il::Gc<crate::UnityEngine::GameObject>, trackingOrigin: crate::GlobalNamespace::OVRManager_TrackingOrigin);
            inst fn Update();
            inst fn UpdateBoundary();
            inst fn UpdateDynamicResolutionVersion();
            inst fn UpdateHMDEvents();
            static fn UpdateInsightPassthrough(shouldBeEnabled: bool);
            static fn UseDirectCompositionFromCmd() -> bool;
            static fn UseExternalCompositionFromCmd() -> bool;
            inst fn _ctor() = ".ctor";
            static fn add_AudioInChanged(value: __il::Gc<crate::System::Action>);
            static fn add_AudioOutChanged(value: __il::Gc<crate::System::Action>);
            static fn add_BoundaryVisibilityChanged(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::OVRPlugin_BoundaryVisibility>>);
            static fn add_DisplayRefreshRateChanged(value: __il::Gc<crate::System::Action_2<f32, f32>>);
            static fn add_HMDAcquired(value: __il::Gc<crate::System::Action>);
            static fn add_HMDLost(value: __il::Gc<crate::System::Action>);
            static fn add_HMDMounted(value: __il::Gc<crate::System::Action>);
            static fn add_HMDUnmounted(value: __il::Gc<crate::System::Action>);
            static fn add_HSWDismissed(value: __il::Gc<crate::System::Action>);
            static fn add_InputFocusAcquired(value: __il::Gc<crate::System::Action>);
            static fn add_InputFocusLost(value: __il::Gc<crate::System::Action>);
            static fn add_PassthroughLayerResumed(value: __il::Gc<crate::System::Action_1<i32>>);
            static fn add_SceneCaptureComplete(value: __il::Gc<crate::System::Action_2<u64, bool>>);
            static fn add_ShareSpacesComplete(value: __il::Gc<crate::System::Action_2<u64, crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>);
            static fn add_SpaceEraseComplete(value: __il::Gc<crate::System::Action_4<u64, bool, crate::System::Guid, crate::GlobalNamespace::OVRPlugin_SpaceStorageLocation>>);
            static fn add_SpaceListSaveComplete(value: __il::Gc<crate::System::Action_2<u64, crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>);
            static fn add_SpaceQueryComplete(value: __il::Gc<crate::System::Action_2<u64, bool>>);
            static fn add_SpaceQueryResults(value: __il::Gc<crate::System::Action_1<u64>>);
            static fn add_SpaceSaveComplete(value: __il::Gc<crate::System::Action_4<u64, crate::GlobalNamespace::OVRSpace, bool, crate::System::Guid>>);
            static fn add_SpaceSetComponentStatusComplete(value: __il::Gc<crate::System::Action_6<u64, bool, crate::GlobalNamespace::OVRSpace, crate::System::Guid, crate::GlobalNamespace::OVRPlugin_SpaceComponentType, bool>>);
            static fn add_SpatialAnchorCreateComplete(value: __il::Gc<crate::System::Action_4<u64, bool, crate::GlobalNamespace::OVRSpace, crate::System::Guid>>);
            static fn add_TrackingAcquired(value: __il::Gc<crate::System::Action>);
            static fn add_TrackingLost(value: __il::Gc<crate::System::Action>);
            static fn add_VrFocusAcquired(value: __il::Gc<crate::System::Action>);
            static fn add_VrFocusLost(value: __il::Gc<crate::System::Action>);
            inst fn get_IsSimultaneousHandsAndControllersSupported() -> bool;
            static fn get_audioInId() -> __il::Gc<__il::Il2CppString>;
            static fn get_audioOutId() -> __il::Gc<__il::Il2CppString>;
            static fn get_batteryLevel() -> f32;
            static fn get_batteryStatus() -> i32;
            static fn get_batteryTemperature() -> f32;
            static fn get_boundary() -> __il::Gc<crate::GlobalNamespace::OVRBoundary>;
            inst fn get_chromatic() -> bool;
            inst fn get_colorGamut() -> crate::GlobalNamespace::OVRManager_ColorSpace;
            static fn get_cpuLevel() -> i32;
            static fn get_display() -> __il::Gc<crate::GlobalNamespace::OVRDisplay>;
            inst fn get_enableDynamicResolution() -> bool;
            static fn get_eyeFovPremultipliedAlphaModeEnabled() -> bool;
            static fn get_eyeTextureFormat() -> crate::GlobalNamespace::OVRManager_EyeTextureFormat;
            static fn get_eyeTrackedFoveatedRenderingEnabled() -> bool;
            static fn get_eyeTrackedFoveatedRenderingSupported() -> bool;
            static fn get_fixedFoveatedRenderingLevel() -> crate::GlobalNamespace::OVRManager_FixedFoveatedRenderingLevel;
            static fn get_fixedFoveatedRenderingSupported() -> bool;
            static fn get_foveatedRenderingLevel() -> crate::GlobalNamespace::OVRManager_FoveatedRenderingLevel;
            static fn get_gpuLevel() -> i32;
            static fn get_gpuUtilLevel() -> f32;
            static fn get_gpuUtilSupported() -> bool;
            static fn get_hasInputFocus() -> bool;
            static fn get_hasVrFocus() -> bool;
            inst fn get_headPoseRelativeOffsetRotation() -> crate::UnityEngine::Vector3;
            inst fn get_headPoseRelativeOffsetTranslation() -> crate::UnityEngine::Vector3;
            static fn get_instance() -> __il::Gc<crate::GlobalNamespace::OVRManager>;
            inst fn get_isBoundaryVisibilitySuppressed() -> bool;
            static fn get_isHmdPresent() -> bool;
            static fn get_isPowerSavingActive() -> bool;
            inst fn get_isSupportedPlatform() -> bool;
            inst fn get_isUserPresent() -> bool;
            inst fn get_monoscopic() -> bool;
            inst fn get_nativeColorGamut() -> crate::GlobalNamespace::OVRManager_ColorSpace;
            static fn get_pluginVersion() -> __il::Gc<crate::System::Version>;
            static fn get_profile() -> __il::Gc<crate::GlobalNamespace::OVRProfile>;
            static fn get_runtimeSettings() -> __il::Gc<crate::GlobalNamespace::OVRRuntimeSettings>;
            static fn get_sdkVersion() -> __il::Gc<crate::System::Version>;
            inst fn get_sharpenType() -> crate::GlobalNamespace::OVRPlugin_LayerSharpenType;
            static fn get_suggestedCpuPerfLevel() -> crate::GlobalNamespace::OVRManager_ProcessorPerformanceLevel;
            static fn get_suggestedGpuPerfLevel() -> crate::GlobalNamespace::OVRManager_ProcessorPerformanceLevel;
            static fn get_systemHeadsetTheme() -> crate::GlobalNamespace::OVRManager_SystemHeadsetTheme;
            static fn get_systemHeadsetType() -> crate::GlobalNamespace::OVRManager_SystemHeadsetType;
            static fn get_tiledMultiResLevel() -> crate::GlobalNamespace::OVRManager_TiledMultiResLevel;
            static fn get_tiledMultiResSupported() -> bool;
            static fn get_tracker() -> __il::Gc<crate::GlobalNamespace::OVRTracker>;
            inst fn get_trackingOriginType() -> crate::GlobalNamespace::OVRManager_TrackingOrigin;
            static fn get_useDynamicFixedFoveatedRendering() -> bool;
            static fn get_useDynamicFoveatedRendering() -> bool;
            static fn get_utilitiesVersion() -> __il::Gc<crate::System::Version>;
            static fn get_volumeLevel() -> f32;
            inst fn get_vsyncCount() -> i32;
            inst fn get_xrApi() -> crate::GlobalNamespace::OVRManager_XrApi;
            inst fn get_xrInstance() -> u64;
            inst fn get_xrSession() -> u64;
            static fn remove_AudioInChanged(value: __il::Gc<crate::System::Action>);
            static fn remove_AudioOutChanged(value: __il::Gc<crate::System::Action>);
            static fn remove_BoundaryVisibilityChanged(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::OVRPlugin_BoundaryVisibility>>);
            static fn remove_DisplayRefreshRateChanged(value: __il::Gc<crate::System::Action_2<f32, f32>>);
            static fn remove_HMDAcquired(value: __il::Gc<crate::System::Action>);
            static fn remove_HMDLost(value: __il::Gc<crate::System::Action>);
            static fn remove_HMDMounted(value: __il::Gc<crate::System::Action>);
            static fn remove_HMDUnmounted(value: __il::Gc<crate::System::Action>);
            static fn remove_HSWDismissed(value: __il::Gc<crate::System::Action>);
            static fn remove_InputFocusAcquired(value: __il::Gc<crate::System::Action>);
            static fn remove_InputFocusLost(value: __il::Gc<crate::System::Action>);
            static fn remove_PassthroughLayerResumed(value: __il::Gc<crate::System::Action_1<i32>>);
            static fn remove_SceneCaptureComplete(value: __il::Gc<crate::System::Action_2<u64, bool>>);
            static fn remove_ShareSpacesComplete(value: __il::Gc<crate::System::Action_2<u64, crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>);
            static fn remove_SpaceEraseComplete(value: __il::Gc<crate::System::Action_4<u64, bool, crate::System::Guid, crate::GlobalNamespace::OVRPlugin_SpaceStorageLocation>>);
            static fn remove_SpaceListSaveComplete(value: __il::Gc<crate::System::Action_2<u64, crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>);
            static fn remove_SpaceQueryComplete(value: __il::Gc<crate::System::Action_2<u64, bool>>);
            static fn remove_SpaceQueryResults(value: __il::Gc<crate::System::Action_1<u64>>);
            static fn remove_SpaceSaveComplete(value: __il::Gc<crate::System::Action_4<u64, crate::GlobalNamespace::OVRSpace, bool, crate::System::Guid>>);
            static fn remove_SpaceSetComponentStatusComplete(value: __il::Gc<crate::System::Action_6<u64, bool, crate::GlobalNamespace::OVRSpace, crate::System::Guid, crate::GlobalNamespace::OVRPlugin_SpaceComponentType, bool>>);
            static fn remove_SpatialAnchorCreateComplete(value: __il::Gc<crate::System::Action_4<u64, bool, crate::GlobalNamespace::OVRSpace, crate::System::Guid>>);
            static fn remove_TrackingAcquired(value: __il::Gc<crate::System::Action>);
            static fn remove_TrackingLost(value: __il::Gc<crate::System::Action>);
            static fn remove_VrFocusAcquired(value: __il::Gc<crate::System::Action>);
            static fn remove_VrFocusLost(value: __il::Gc<crate::System::Action>);
            static fn set_boundary(value: __il::Gc<crate::GlobalNamespace::OVRBoundary>);
            inst fn set_chromatic(value: bool);
            inst fn set_colorGamut(value: crate::GlobalNamespace::OVRManager_ColorSpace);
            static fn set_cpuLevel(value: i32);
            static fn set_display(value: __il::Gc<crate::GlobalNamespace::OVRDisplay>);
            inst fn set_enableDynamicResolution(value: bool);
            static fn set_eyeFovPremultipliedAlphaModeEnabled(value: bool);
            static fn set_eyeTextureFormat(value: crate::GlobalNamespace::OVRManager_EyeTextureFormat);
            static fn set_eyeTrackedFoveatedRenderingEnabled(value: bool);
            static fn set_fixedFoveatedRenderingLevel(value: crate::GlobalNamespace::OVRManager_FixedFoveatedRenderingLevel);
            static fn set_foveatedRenderingLevel(value: crate::GlobalNamespace::OVRManager_FoveatedRenderingLevel);
            static fn set_gpuLevel(value: i32);
            static fn set_hasVrFocus(value: bool);
            inst fn set_headPoseRelativeOffsetRotation(value: crate::UnityEngine::Vector3);
            inst fn set_headPoseRelativeOffsetTranslation(value: crate::UnityEngine::Vector3);
            static fn set_instance(value: __il::Gc<crate::GlobalNamespace::OVRManager>);
            inst fn set_isBoundaryVisibilitySuppressed(value: bool);
            inst fn set_isSupportedPlatform(value: bool);
            inst fn set_isUserPresent(value: bool);
            inst fn set_monoscopic(value: bool);
            static fn set_runtimeSettings(value: __il::Gc<crate::GlobalNamespace::OVRRuntimeSettings>);
            inst fn set_sharpenType(value: crate::GlobalNamespace::OVRPlugin_LayerSharpenType);
            static fn set_suggestedCpuPerfLevel(value: crate::GlobalNamespace::OVRManager_ProcessorPerformanceLevel);
            static fn set_suggestedGpuPerfLevel(value: crate::GlobalNamespace::OVRManager_ProcessorPerformanceLevel);
            static fn set_tiledMultiResLevel(value: crate::GlobalNamespace::OVRManager_TiledMultiResLevel);
            static fn set_tracker(value: __il::Gc<crate::GlobalNamespace::OVRTracker>);
            inst fn set_trackingOriginType(value: crate::GlobalNamespace::OVRManager_TrackingOrigin);
            static fn set_useDynamicFixedFoveatedRendering(value: bool);
            static fn set_useDynamicFoveatedRendering(value: bool);
            inst fn set_vsyncCount(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_OVRManager+CameraDevice")]
cordl_type! {
    #[il2cpp("", "OVRManager/CameraDevice")]
    enum OVRManager_CameraDevice: i32 {
        WebCamera0 = 0i32,
        WebCamera1 = 1i32,
        ZEDCamera = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRManager+ColorSpace")]
cordl_type! {
    #[il2cpp("", "OVRManager/ColorSpace")]
    enum OVRManager_ColorSpace: i32 {
        Adobe_RGB = 8i32,
        P3 = 7i32,
        Quest = 6i32,
        Rec_2020 = 2i32,
        Rec_709 = 3i32,
        Rift_CV1 = 4i32,
        Rift_S = 5i32,
        Unknown = 0i32,
        Unmanaged = 1i32,
    }
}
#[cfg(feature = "cordl_class_OVRManager+CompositionMethod")]
cordl_type! {
    #[il2cpp("", "OVRManager/CompositionMethod")]
    enum OVRManager_CompositionMethod: i32 {
        Direct = 1i32,
        External = 0i32,
    }
}
#[cfg(feature = "cordl_class_OVRManager+ControllerDrivenHandPosesType")]
cordl_type! {
    #[il2cpp("", "OVRManager/ControllerDrivenHandPosesType")]
    enum OVRManager_ControllerDrivenHandPosesType: i32 {
        ConformingToController = 1i32,
        Natural = 2i32,
        None = 0i32,
    }
}
#[cfg(feature = "cordl_class_OVRManager+DepthQuality")]
cordl_type! {
    #[il2cpp("", "OVRManager/DepthQuality")]
    enum OVRManager_DepthQuality: i32 {
        High = 2i32,
        Low = 0i32,
        Medium = 1i32,
    }
}
#[cfg(feature = "cordl_class_OVRManager+EventListener")]
cordl_type! {
    #[il2cpp("", "OVRManager/EventListener", feature = "OVRManager+EventListener")]
    interface OVRManager_EventListener, contract = OVRManager_EventListener_Methods {
        methods {
            virtual(0) fn OnEvent(eventData: crate::GlobalNamespace::OVRPlugin_EventDataBuffer);
        }
    }
}
#[cfg(feature = "cordl_class_OVRManager+EyeTextureFormat")]
cordl_type! {
    #[il2cpp("", "OVRManager/EyeTextureFormat")]
    enum OVRManager_EyeTextureFormat: i32 {
        Default = 0i32,
        R11G11B10_FP = 3i32,
        R16G16B16A16_FP = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRManager+FixedFoveatedRenderingLevel")]
cordl_type! {
    #[il2cpp("", "OVRManager/FixedFoveatedRenderingLevel")]
    enum OVRManager_FixedFoveatedRenderingLevel: i32 {
        High = 3i32,
        HighTop = 4i32,
        Low = 1i32,
        Medium = 2i32,
        Off = 0i32,
    }
}
#[cfg(feature = "cordl_class_OVRManager+FoveatedRenderingLevel")]
cordl_type! {
    #[il2cpp("", "OVRManager/FoveatedRenderingLevel")]
    enum OVRManager_FoveatedRenderingLevel: i32 {
        High = 3i32,
        HighTop = 4i32,
        Low = 1i32,
        Medium = 2i32,
        Off = 0i32,
    }
}
#[cfg(feature = "cordl_class_OVRManager+InstantiateMrcCameraDelegate")]
cordl_type! {
    #[il2cpp("", "OVRManager/InstantiateMrcCameraDelegate", feature = "OVRManager+InstantiateMrcCameraDelegate")]
    class OVRManager_InstantiateMrcCameraDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(mainCameraGameObject: __il::Gc<crate::UnityEngine::GameObject>, cameraType: crate::GlobalNamespace::OVRManager_MrcCameraType, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<crate::UnityEngine::GameObject>;
            virtual(13) fn Invoke(mainCameraGameObject: __il::Gc<crate::UnityEngine::GameObject>, cameraType: crate::GlobalNamespace::OVRManager_MrcCameraType) -> __il::Gc<crate::UnityEngine::GameObject>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRManager+MrcActivationMode")]
cordl_type! {
    #[il2cpp("", "OVRManager/MrcActivationMode")]
    enum OVRManager_MrcActivationMode: i32 {
        Automatic = 0i32,
        Disabled = 1i32,
    }
}
#[cfg(feature = "cordl_class_OVRManager+MrcCameraType")]
cordl_type! {
    #[il2cpp("", "OVRManager/MrcCameraType")]
    enum OVRManager_MrcCameraType: i32 {
        Background = 2i32,
        Foreground = 1i32,
        Normal = 0i32,
    }
}
#[cfg(feature = "cordl_class_OVRManager+Observable_1")]
cordl_type! {
    #[il2cpp("", "OVRManager/Observable`1", feature = "OVRManager+Observable_1")]
    class OVRManager_Observable_1<T>: __il::Il2CppObject {
        fields {
            pub _value: T,
            pub OnChanged: __il::Gc<crate::System::Action_1<T>>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_T1(defaultValue: T);
            ctor fn New_T_Action_1_2(defaultValue: T, callback: __il::Gc<crate::System::Action_1<T>>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_T1(defaultValue: T) = ".ctor";
            inst fn _ctor_T_Action_1_2(defaultValue: T, callback: __il::Gc<crate::System::Action_1<T>>) = ".ctor";
            inst fn get_Value() -> T;
            inst fn set_Value(value: T);
        }
    }
}
#[cfg(feature = "cordl_class_OVRManager+PassthroughCapabilities")]
cordl_type! {
    #[il2cpp("", "OVRManager/PassthroughCapabilities", feature = "OVRManager+PassthroughCapabilities")]
    class OVRManager_PassthroughCapabilities: __il::Il2CppObject {
        fields {
            pub _SupportsPassthrough_k__BackingField: bool,
            pub _SupportsColorPassthrough_k__BackingField: bool,
            pub _MaxColorLutResolution_k__BackingField: u32,
        }
        methods {
            ctor fn New(supportsPassthrough: bool, supportsColorPassthrough: bool, maxColorLutResolution: u32);
            inst fn _ctor(supportsPassthrough: bool, supportsColorPassthrough: bool, maxColorLutResolution: u32) = ".ctor";
            inst fn get_MaxColorLutResolution() -> u32;
            inst fn get_SupportsColorPassthrough() -> bool;
            inst fn get_SupportsPassthrough() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRManager+PassthroughInitializationState")]
cordl_type! {
    #[il2cpp("", "OVRManager/PassthroughInitializationState")]
    enum OVRManager_PassthroughInitializationState: i32 {
        Failed = 3i32,
        Initialized = 2i32,
        Pending = 1i32,
        Unspecified = 0i32,
    }
}
#[cfg(feature = "cordl_class_OVRManager+ProcessorPerformanceLevel")]
cordl_type! {
    #[il2cpp("", "OVRManager/ProcessorPerformanceLevel")]
    enum OVRManager_ProcessorPerformanceLevel: i32 {
        Boost = 3i32,
        PowerSavings = 0i32,
        SustainedHigh = 2i32,
        SustainedLow = 1i32,
    }
}
#[cfg(feature = "cordl_class_OVRManager+SystemHeadsetTheme")]
cordl_type! {
    #[il2cpp("", "OVRManager/SystemHeadsetTheme")]
    enum OVRManager_SystemHeadsetTheme: i32 {
        Dark = 0i32,
        Light = 1i32,
    }
}
#[cfg(feature = "cordl_class_OVRManager+SystemHeadsetType")]
cordl_type! {
    #[il2cpp("", "OVRManager/SystemHeadsetType")]
    enum OVRManager_SystemHeadsetType: i32 {
        Meta_Link_Quest_3 = 4104i32,
        Meta_Link_Quest_3S = 4105i32,
        Meta_Link_Quest_Pro = 4103i32,
        Meta_Quest_3 = 11i32,
        Meta_Quest_3S = 12i32,
        Meta_Quest_Pro = 10i32,
        None = 0i32,
        Oculus_Link_Quest = 4101i32,
        Oculus_Link_Quest_2 = 4102i32,
        Oculus_Quest = 8i32,
        Oculus_Quest_2 = 9i32,
        PC_Placeholder_4106 = 4106i32,
        PC_Placeholder_4107 = 4107i32,
        PC_Placeholder_4108 = 4108i32,
        PC_Placeholder_4109 = 4109i32,
        PC_Placeholder_4110 = 4110i32,
        PC_Placeholder_4111 = 4111i32,
        PC_Placeholder_4112 = 4112i32,
        PC_Placeholder_4113 = 4113i32,
        Placeholder_13 = 13i32,
        Placeholder_14 = 14i32,
        Placeholder_15 = 15i32,
        Placeholder_16 = 16i32,
        Placeholder_17 = 17i32,
        Placeholder_18 = 18i32,
        Placeholder_19 = 19i32,
        Placeholder_20 = 20i32,
        Rift_CB = 4099i32,
        Rift_CV1 = 4098i32,
        Rift_DK1 = 4096i32,
        Rift_DK2 = 4097i32,
        Rift_S = 4100i32,
    }
}
#[cfg(feature = "cordl_class_OVRManager+TiledMultiResLevel")]
cordl_type! {
    #[il2cpp("", "OVRManager/TiledMultiResLevel")]
    enum OVRManager_TiledMultiResLevel: i32 {
        LMSHigh = 3i32,
        LMSHighTop = 4i32,
        LMSLow = 1i32,
        LMSMedium = 2i32,
        Off = 0i32,
    }
}
#[cfg(feature = "cordl_class_OVRManager+TrackingOrigin")]
cordl_type! {
    #[il2cpp("", "OVRManager/TrackingOrigin")]
    enum OVRManager_TrackingOrigin: i32 {
        EyeLevel = 0i32,
        FloorLevel = 1i32,
        Stage = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRManager+VirtualGreenScreenType")]
cordl_type! {
    #[il2cpp("", "OVRManager/VirtualGreenScreenType")]
    enum OVRManager_VirtualGreenScreenType: i32 {
        Off = 0i32,
        OuterBoundary = 1i32,
        PlayArea = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRManager+XRDevice")]
cordl_type! {
    #[il2cpp("", "OVRManager/XRDevice")]
    enum OVRManager_XRDevice: i32 {
        Oculus = 1i32,
        OpenVR = 2i32,
        Unknown = 0i32,
    }
}
#[cfg(feature = "cordl_class_OVRManager+XrApi")]
cordl_type! {
    #[il2cpp("", "OVRManager/XrApi")]
    enum OVRManager_XrApi: i32 {
        CAPI = 1i32,
        OpenXR = 3i32,
        Unknown = 0i32,
        VRAPI = 2i32,
    }
}
