use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRPlugin")]
cordl_type! {
    #[il2cpp("", "OVRPlugin", feature = "OVRPlugin")]
    class OVRPlugin: __il::Il2CppObject {
        consts {
            AppPerfFrameStatsMaxCount: i32 = 5i32;
            EventDataBufferSize: i32 = 4000i32;
            MaxQuerySpacesByGroup: i32 = 1024i32;
            OverlayShapeFlagShift: i32 = 4i32;
            RENDER_MODEL_NULL_KEY: i32 = 0i32;
            SpaceFilterInfoComponentsMaxSize: i32 = 16i32;
            SpaceFilterInfoIdsMaxSize: i32 = 1024i32;
            SpatialEntityMaxQueryResultsPerEvent: i32 = 128i32;
            isSupportedPlatform: bool = true;
            pluginName: &'static str = "OVRPlugin";
        }
        types {
            #[cfg(feature = "OVRPlugin+ActionTypes")]
            pub ActionTypes = crate::GlobalNamespace::OVRPlugin_ActionTypes;
            #[cfg(feature = "OVRPlugin+AppPerfFrameStats")]
            pub AppPerfFrameStats = crate::GlobalNamespace::OVRPlugin_AppPerfFrameStats;
            #[cfg(feature = "OVRPlugin+AppPerfStats")]
            pub AppPerfStats = crate::GlobalNamespace::OVRPlugin_AppPerfStats;
            #[cfg(feature = "OVRPlugin+BatteryStatus")]
            pub BatteryStatus = crate::GlobalNamespace::OVRPlugin_BatteryStatus;
            #[cfg(feature = "OVRPlugin+BlendFactor")]
            pub BlendFactor = crate::GlobalNamespace::OVRPlugin_BlendFactor;
            #[cfg(feature = "OVRPlugin+BodyJointLocation")]
            pub BodyJointLocation = crate::GlobalNamespace::OVRPlugin_BodyJointLocation;
            #[cfg(feature = "OVRPlugin+BodyJointSet")]
            pub BodyJointSet = crate::GlobalNamespace::OVRPlugin_BodyJointSet;
            #[cfg(feature = "OVRPlugin+BodyState")]
            pub BodyState = crate::GlobalNamespace::OVRPlugin_BodyState;
            #[cfg(feature = "OVRPlugin+BodyState4Internal")]
            pub BodyState4Internal = crate::GlobalNamespace::OVRPlugin_BodyState4Internal;
            #[cfg(feature = "OVRPlugin+BodyStateInternal")]
            pub BodyStateInternal = crate::GlobalNamespace::OVRPlugin_BodyStateInternal;
            #[cfg(feature = "OVRPlugin+BodyTrackingCalibrationInfo")]
            pub BodyTrackingCalibrationInfo = crate::GlobalNamespace::OVRPlugin_BodyTrackingCalibrationInfo;
            #[cfg(feature = "OVRPlugin+BodyTrackingCalibrationState")]
            pub BodyTrackingCalibrationState = crate::GlobalNamespace::OVRPlugin_BodyTrackingCalibrationState;
            #[cfg(feature = "OVRPlugin+BodyTrackingFidelity2")]
            pub BodyTrackingFidelity2 = crate::GlobalNamespace::OVRPlugin_BodyTrackingFidelity2;
            #[cfg(feature = "OVRPlugin+Bone")]
            pub Bone = crate::GlobalNamespace::OVRPlugin_Bone;
            #[cfg(feature = "OVRPlugin+BoneCapsule")]
            pub BoneCapsule = crate::GlobalNamespace::OVRPlugin_BoneCapsule;
            #[cfg(feature = "OVRPlugin+BoneId")]
            pub BoneId = crate::GlobalNamespace::OVRPlugin_BoneId;
            #[cfg(feature = "OVRPlugin+Bool")]
            pub Bool = crate::GlobalNamespace::OVRPlugin_Bool;
            #[cfg(feature = "OVRPlugin+BoundaryGeometry")]
            pub BoundaryGeometry = crate::GlobalNamespace::OVRPlugin_BoundaryGeometry;
            #[cfg(feature = "OVRPlugin+BoundaryTestResult")]
            pub BoundaryTestResult = crate::GlobalNamespace::OVRPlugin_BoundaryTestResult;
            #[cfg(feature = "OVRPlugin+BoundaryType")]
            pub BoundaryType = crate::GlobalNamespace::OVRPlugin_BoundaryType;
            #[cfg(feature = "OVRPlugin+BoundaryVisibility")]
            pub BoundaryVisibility = crate::GlobalNamespace::OVRPlugin_BoundaryVisibility;
            #[cfg(feature = "OVRPlugin+Boundsf")]
            pub Boundsf = crate::GlobalNamespace::OVRPlugin_Boundsf;
            #[cfg(feature = "OVRPlugin+CameraAnchorType")]
            pub CameraAnchorType = crate::GlobalNamespace::OVRPlugin_CameraAnchorType;
            #[cfg(feature = "OVRPlugin+CameraDevice")]
            pub CameraDevice = crate::GlobalNamespace::OVRPlugin_CameraDevice;
            #[cfg(feature = "OVRPlugin+CameraDeviceDepthQuality")]
            pub CameraDeviceDepthQuality = crate::GlobalNamespace::OVRPlugin_CameraDeviceDepthQuality;
            #[cfg(feature = "OVRPlugin+CameraDeviceDepthSensingMode")]
            pub CameraDeviceDepthSensingMode = crate::GlobalNamespace::OVRPlugin_CameraDeviceDepthSensingMode;
            #[cfg(feature = "OVRPlugin+CameraDeviceIntrinsicsParameters")]
            pub CameraDeviceIntrinsicsParameters = crate::GlobalNamespace::OVRPlugin_CameraDeviceIntrinsicsParameters;
            #[cfg(feature = "OVRPlugin+CameraExtrinsics")]
            pub CameraExtrinsics = crate::GlobalNamespace::OVRPlugin_CameraExtrinsics;
            #[cfg(feature = "OVRPlugin+CameraIntrinsics")]
            pub CameraIntrinsics = crate::GlobalNamespace::OVRPlugin_CameraIntrinsics;
            #[cfg(feature = "OVRPlugin+CameraStatus")]
            pub CameraStatus = crate::GlobalNamespace::OVRPlugin_CameraStatus;
            #[cfg(feature = "OVRPlugin+ColocationSessionStartAdvertisementInfo")]
            pub ColocationSessionStartAdvertisementInfo = crate::GlobalNamespace::OVRPlugin_ColocationSessionStartAdvertisementInfo;
            #[cfg(feature = "OVRPlugin+ColorSpace")]
            pub ColorSpace = crate::GlobalNamespace::OVRPlugin_ColorSpace;
            #[cfg(feature = "OVRPlugin+Colorf")]
            pub Colorf = crate::GlobalNamespace::OVRPlugin_Colorf;
            #[cfg(feature = "OVRPlugin+Controller")]
            pub Controller = crate::GlobalNamespace::OVRPlugin_Controller;
            #[cfg(feature = "OVRPlugin+ControllerState")]
            pub ControllerState = crate::GlobalNamespace::OVRPlugin_ControllerState;
            #[cfg(feature = "OVRPlugin+ControllerState2")]
            pub ControllerState2 = crate::GlobalNamespace::OVRPlugin_ControllerState2;
            #[cfg(feature = "OVRPlugin+ControllerState4")]
            pub ControllerState4 = crate::GlobalNamespace::OVRPlugin_ControllerState4;
            #[cfg(feature = "OVRPlugin+ControllerState5")]
            pub ControllerState5 = crate::GlobalNamespace::OVRPlugin_ControllerState5;
            #[cfg(feature = "OVRPlugin+ControllerState6")]
            pub ControllerState6 = crate::GlobalNamespace::OVRPlugin_ControllerState6;
            #[cfg(feature = "OVRPlugin+DynamicObjectClass")]
            pub DynamicObjectClass = crate::GlobalNamespace::OVRPlugin_DynamicObjectClass;
            #[cfg(feature = "OVRPlugin+DynamicObjectData")]
            pub DynamicObjectData = crate::GlobalNamespace::OVRPlugin_DynamicObjectData;
            #[cfg(feature = "OVRPlugin+DynamicObjectTrackedClassesSetInfo")]
            pub DynamicObjectTrackedClassesSetInfo = crate::GlobalNamespace::OVRPlugin_DynamicObjectTrackedClassesSetInfo;
            #[cfg(feature = "OVRPlugin+EventDataBuffer")]
            pub EventDataBuffer = crate::GlobalNamespace::OVRPlugin_EventDataBuffer;
            #[cfg(feature = "OVRPlugin+EventType")]
            pub EventType = crate::GlobalNamespace::OVRPlugin_EventType;
            #[cfg(feature = "OVRPlugin+Eye")]
            pub Eye = crate::GlobalNamespace::OVRPlugin_Eye;
            #[cfg(feature = "OVRPlugin+EyeGazeState")]
            pub EyeGazeState = crate::GlobalNamespace::OVRPlugin_EyeGazeState;
            #[cfg(feature = "OVRPlugin+EyeGazesState")]
            pub EyeGazesState = crate::GlobalNamespace::OVRPlugin_EyeGazesState;
            #[cfg(feature = "OVRPlugin+EyeGazesStateInternal")]
            pub EyeGazesStateInternal = crate::GlobalNamespace::OVRPlugin_EyeGazesStateInternal;
            #[cfg(feature = "OVRPlugin+EyeTextureFormat")]
            pub EyeTextureFormat = crate::GlobalNamespace::OVRPlugin_EyeTextureFormat;
            #[cfg(feature = "OVRPlugin+FaceConstants")]
            pub FaceConstants = crate::GlobalNamespace::OVRPlugin_FaceConstants;
            #[cfg(feature = "OVRPlugin+FaceExpression")]
            pub FaceExpression = crate::GlobalNamespace::OVRPlugin_FaceExpression;
            #[cfg(feature = "OVRPlugin+FaceExpression2")]
            pub FaceExpression2 = crate::GlobalNamespace::OVRPlugin_FaceExpression2;
            #[cfg(feature = "OVRPlugin+FaceExpressionStatus")]
            pub FaceExpressionStatus = crate::GlobalNamespace::OVRPlugin_FaceExpressionStatus;
            #[cfg(feature = "OVRPlugin+FaceExpressionStatusInternal")]
            pub FaceExpressionStatusInternal = crate::GlobalNamespace::OVRPlugin_FaceExpressionStatusInternal;
            #[cfg(feature = "OVRPlugin+FaceRegionConfidence")]
            pub FaceRegionConfidence = crate::GlobalNamespace::OVRPlugin_FaceRegionConfidence;
            #[cfg(feature = "OVRPlugin+FaceState")]
            pub FaceState = crate::GlobalNamespace::OVRPlugin_FaceState;
            #[cfg(feature = "OVRPlugin+FaceState2Internal")]
            pub FaceState2Internal = crate::GlobalNamespace::OVRPlugin_FaceState2Internal;
            #[cfg(feature = "OVRPlugin+FaceStateInternal")]
            pub FaceStateInternal = crate::GlobalNamespace::OVRPlugin_FaceStateInternal;
            #[cfg(feature = "OVRPlugin+FaceTrackingDataSource")]
            pub FaceTrackingDataSource = crate::GlobalNamespace::OVRPlugin_FaceTrackingDataSource;
            #[cfg(feature = "OVRPlugin+FaceViseme")]
            pub FaceViseme = crate::GlobalNamespace::OVRPlugin_FaceViseme;
            #[cfg(feature = "OVRPlugin+FaceVisemesState")]
            pub FaceVisemesState = crate::GlobalNamespace::OVRPlugin_FaceVisemesState;
            #[cfg(feature = "OVRPlugin+FaceVisemesStateInternal")]
            pub FaceVisemesStateInternal = crate::GlobalNamespace::OVRPlugin_FaceVisemesStateInternal;
            #[cfg(feature = "OVRPlugin+FeatureType")]
            pub FeatureType = crate::GlobalNamespace::OVRPlugin_FeatureType;
            #[cfg(feature = "OVRPlugin+FixedFoveatedRenderingLevel")]
            pub FixedFoveatedRenderingLevel = crate::GlobalNamespace::OVRPlugin_FixedFoveatedRenderingLevel;
            #[cfg(feature = "OVRPlugin+FoveatedRenderingLevel")]
            pub FoveatedRenderingLevel = crate::GlobalNamespace::OVRPlugin_FoveatedRenderingLevel;
            #[cfg(feature = "OVRPlugin+Fovf")]
            pub Fovf = crate::GlobalNamespace::OVRPlugin_Fovf;
            #[cfg(feature = "OVRPlugin+FovfPair")]
            pub FovfPair = crate::GlobalNamespace::OVRPlugin_FovfPair;
            #[cfg(feature = "OVRPlugin+Frustumf")]
            pub Frustumf = crate::GlobalNamespace::OVRPlugin_Frustumf;
            #[cfg(feature = "OVRPlugin+Frustumf2")]
            pub Frustumf2 = crate::GlobalNamespace::OVRPlugin_Frustumf2;
            #[cfg(feature = "OVRPlugin+FutureState")]
            pub FutureState = crate::GlobalNamespace::OVRPlugin_FutureState;
            #[cfg(feature = "OVRPlugin+GUID")]
            pub GUID = crate::GlobalNamespace::OVRPlugin_GUID;
            #[cfg(feature = "OVRPlugin+GetBoneSkeleton2Delegate")]
            pub GetBoneSkeleton2Delegate = crate::GlobalNamespace::OVRPlugin_GetBoneSkeleton2Delegate;
            #[cfg(feature = "OVRPlugin+GetBoneSkeleton3Delegate")]
            pub GetBoneSkeleton3Delegate = crate::GlobalNamespace::OVRPlugin_GetBoneSkeleton3Delegate;
            #[cfg(feature = "OVRPlugin+Hand")]
            pub Hand = crate::GlobalNamespace::OVRPlugin_Hand;
            #[cfg(feature = "OVRPlugin+HandFinger")]
            pub HandFinger = crate::GlobalNamespace::OVRPlugin_HandFinger;
            #[cfg(feature = "OVRPlugin+HandFingerPinch")]
            pub HandFingerPinch = crate::GlobalNamespace::OVRPlugin_HandFingerPinch;
            #[cfg(feature = "OVRPlugin+HandState")]
            pub HandState = crate::GlobalNamespace::OVRPlugin_HandState;
            #[cfg(feature = "OVRPlugin+HandState3Internal")]
            pub HandState3Internal = crate::GlobalNamespace::OVRPlugin_HandState3Internal;
            #[cfg(feature = "OVRPlugin+HandStateInternal")]
            pub HandStateInternal = crate::GlobalNamespace::OVRPlugin_HandStateInternal;
            #[cfg(feature = "OVRPlugin+HandStatus")]
            pub HandStatus = crate::GlobalNamespace::OVRPlugin_HandStatus;
            #[cfg(feature = "OVRPlugin+HandTrackingState")]
            pub HandTrackingState = crate::GlobalNamespace::OVRPlugin_HandTrackingState;
            #[cfg(feature = "OVRPlugin+HandTrackingStateInternal")]
            pub HandTrackingStateInternal = crate::GlobalNamespace::OVRPlugin_HandTrackingStateInternal;
            #[cfg(feature = "OVRPlugin+Handedness")]
            pub Handedness = crate::GlobalNamespace::OVRPlugin_Handedness;
            #[cfg(feature = "OVRPlugin+HapticsAmplitudeEnvelopeVibration")]
            pub HapticsAmplitudeEnvelopeVibration = crate::GlobalNamespace::OVRPlugin_HapticsAmplitudeEnvelopeVibration;
            #[cfg(feature = "OVRPlugin+HapticsBuffer")]
            pub HapticsBuffer = crate::GlobalNamespace::OVRPlugin_HapticsBuffer;
            #[cfg(feature = "OVRPlugin+HapticsConstants")]
            pub HapticsConstants = crate::GlobalNamespace::OVRPlugin_HapticsConstants;
            #[cfg(feature = "OVRPlugin+HapticsDesc")]
            pub HapticsDesc = crate::GlobalNamespace::OVRPlugin_HapticsDesc;
            #[cfg(feature = "OVRPlugin+HapticsLocation")]
            pub HapticsLocation = crate::GlobalNamespace::OVRPlugin_HapticsLocation;
            #[cfg(feature = "OVRPlugin+HapticsPcmVibration")]
            pub HapticsPcmVibration = crate::GlobalNamespace::OVRPlugin_HapticsPcmVibration;
            #[cfg(feature = "OVRPlugin+HapticsState")]
            pub HapticsState = crate::GlobalNamespace::OVRPlugin_HapticsState;
            #[cfg(feature = "OVRPlugin+InsightPassthroughColorMapType")]
            pub InsightPassthroughColorMapType = crate::GlobalNamespace::OVRPlugin_InsightPassthroughColorMapType;
            #[cfg(feature = "OVRPlugin+InsightPassthroughKeyboardHandsIntensity")]
            pub InsightPassthroughKeyboardHandsIntensity = crate::GlobalNamespace::OVRPlugin_InsightPassthroughKeyboardHandsIntensity;
            #[cfg(feature = "OVRPlugin+InsightPassthroughStyle")]
            pub InsightPassthroughStyle = crate::GlobalNamespace::OVRPlugin_InsightPassthroughStyle;
            #[cfg(feature = "OVRPlugin+InsightPassthroughStyle2")]
            pub InsightPassthroughStyle2 = crate::GlobalNamespace::OVRPlugin_InsightPassthroughStyle2;
            #[cfg(feature = "OVRPlugin+InsightPassthroughStyleFlags")]
            pub InsightPassthroughStyleFlags = crate::GlobalNamespace::OVRPlugin_InsightPassthroughStyleFlags;
            #[cfg(feature = "OVRPlugin+InteractionProfile")]
            pub InteractionProfile = crate::GlobalNamespace::OVRPlugin_InteractionProfile;
            #[cfg(feature = "OVRPlugin+KeyboardDescription")]
            pub KeyboardDescription = crate::GlobalNamespace::OVRPlugin_KeyboardDescription;
            #[cfg(feature = "OVRPlugin+KeyboardDescriptionConstants")]
            pub KeyboardDescriptionConstants = crate::GlobalNamespace::OVRPlugin_KeyboardDescriptionConstants;
            #[cfg(feature = "OVRPlugin+KeyboardState")]
            pub KeyboardState = crate::GlobalNamespace::OVRPlugin_KeyboardState;
            #[cfg(feature = "OVRPlugin+Ktx")]
            pub Ktx = crate::GlobalNamespace::OVRPlugin_Ktx;
            #[cfg(feature = "OVRPlugin+LayerDesc")]
            pub LayerDesc = crate::GlobalNamespace::OVRPlugin_LayerDesc;
            #[cfg(feature = "OVRPlugin+LayerFlags")]
            pub LayerFlags = crate::GlobalNamespace::OVRPlugin_LayerFlags;
            #[cfg(feature = "OVRPlugin+LayerLayout")]
            pub LayerLayout = crate::GlobalNamespace::OVRPlugin_LayerLayout;
            #[cfg(feature = "OVRPlugin+LayerSharpenType")]
            pub LayerSharpenType = crate::GlobalNamespace::OVRPlugin_LayerSharpenType;
            #[cfg(feature = "OVRPlugin+LayerSubmit")]
            pub LayerSubmit = crate::GlobalNamespace::OVRPlugin_LayerSubmit;
            #[cfg(feature = "OVRPlugin+LayerSuperSamplingType")]
            pub LayerSuperSamplingType = crate::GlobalNamespace::OVRPlugin_LayerSuperSamplingType;
            #[cfg(feature = "OVRPlugin+LogCallback2DelegateType")]
            pub LogCallback2DelegateType = crate::GlobalNamespace::OVRPlugin_LogCallback2DelegateType;
            #[cfg(feature = "OVRPlugin+LogLevel")]
            pub LogLevel = crate::GlobalNamespace::OVRPlugin_LogLevel;
            #[cfg(feature = "OVRPlugin+Media")]
            pub Media = crate::GlobalNamespace::OVRPlugin_Media;
            #[cfg(feature = "OVRPlugin+Mesh")]
            pub Mesh = crate::GlobalNamespace::OVRPlugin_Mesh;
            #[cfg(feature = "OVRPlugin+MeshConstants")]
            pub MeshConstants = crate::GlobalNamespace::OVRPlugin_MeshConstants;
            #[cfg(feature = "OVRPlugin+MeshType")]
            pub MeshType = crate::GlobalNamespace::OVRPlugin_MeshType;
            #[cfg(feature = "OVRPlugin+MicrogestureType")]
            pub MicrogestureType = crate::GlobalNamespace::OVRPlugin_MicrogestureType;
            #[cfg(feature = "OVRPlugin+Node")]
            pub Node = crate::GlobalNamespace::OVRPlugin_Node;
            #[cfg(feature = "OVRPlugin+OVRP_0_1_0")]
            pub OVRP_0_1_0 = crate::GlobalNamespace::OVRPlugin_OVRP_0_1_0;
            #[cfg(feature = "OVRPlugin+OVRP_0_1_1")]
            pub OVRP_0_1_1 = crate::GlobalNamespace::OVRPlugin_OVRP_0_1_1;
            #[cfg(feature = "OVRPlugin+OVRP_0_1_2")]
            pub OVRP_0_1_2 = crate::GlobalNamespace::OVRPlugin_OVRP_0_1_2;
            #[cfg(feature = "OVRPlugin+OVRP_0_1_3")]
            pub OVRP_0_1_3 = crate::GlobalNamespace::OVRPlugin_OVRP_0_1_3;
            #[cfg(feature = "OVRPlugin+OVRP_0_5_0")]
            pub OVRP_0_5_0 = crate::GlobalNamespace::OVRPlugin_OVRP_0_5_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_0_0")]
            pub OVRP_1_0_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_0_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_100_0")]
            pub OVRP_1_100_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_100_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_101_0")]
            pub OVRP_1_101_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_101_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_102_0")]
            pub OVRP_1_102_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_102_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_103_0")]
            pub OVRP_1_103_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_103_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_104_0")]
            pub OVRP_1_104_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_104_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_105_0")]
            pub OVRP_1_105_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_105_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_106_0")]
            pub OVRP_1_106_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_106_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_107_0")]
            pub OVRP_1_107_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_107_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_108_0")]
            pub OVRP_1_108_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_108_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_109_0")]
            pub OVRP_1_109_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_109_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_10_0")]
            pub OVRP_1_10_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_10_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_110_0")]
            pub OVRP_1_110_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_110_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_111_0")]
            pub OVRP_1_111_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_111_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_112_0")]
            pub OVRP_1_112_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_112_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_113_0")]
            pub OVRP_1_113_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_113_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_114_0")]
            pub OVRP_1_114_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_114_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_115_0")]
            pub OVRP_1_115_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_115_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_116_0")]
            pub OVRP_1_116_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_116_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_117_0")]
            pub OVRP_1_117_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_117_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_118_0")]
            pub OVRP_1_118_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_118_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_119_0")]
            pub OVRP_1_119_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_119_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_11_0")]
            pub OVRP_1_11_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_11_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_120_0")]
            pub OVRP_1_120_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_120_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_121_0")]
            pub OVRP_1_121_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_121_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_122_0")]
            pub OVRP_1_122_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_122_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_123_0")]
            pub OVRP_1_123_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_123_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_124_0")]
            pub OVRP_1_124_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_124_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_125_0")]
            pub OVRP_1_125_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_125_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_126_0")]
            pub OVRP_1_126_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_126_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_127_0")]
            pub OVRP_1_127_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_127_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_128_0")]
            pub OVRP_1_128_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_128_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_129_0")]
            pub OVRP_1_129_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_129_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_12_0")]
            pub OVRP_1_12_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_12_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_15_0")]
            pub OVRP_1_15_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_15_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_16_0")]
            pub OVRP_1_16_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_16_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_17_0")]
            pub OVRP_1_17_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_17_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_18_0")]
            pub OVRP_1_18_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_18_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_19_0")]
            pub OVRP_1_19_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_19_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_1_0")]
            pub OVRP_1_1_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_1_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_21_0")]
            pub OVRP_1_21_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_21_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_28_0")]
            pub OVRP_1_28_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_28_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_29_0")]
            pub OVRP_1_29_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_29_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_2_0")]
            pub OVRP_1_2_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_2_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_30_0")]
            pub OVRP_1_30_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_30_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_31_0")]
            pub OVRP_1_31_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_31_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_32_0")]
            pub OVRP_1_32_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_32_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_34_0")]
            pub OVRP_1_34_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_34_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_35_0")]
            pub OVRP_1_35_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_35_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_36_0")]
            pub OVRP_1_36_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_36_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_37_0")]
            pub OVRP_1_37_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_37_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_38_0")]
            pub OVRP_1_38_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_38_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_39_0")]
            pub OVRP_1_39_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_39_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_3_0")]
            pub OVRP_1_3_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_3_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_40_0")]
            pub OVRP_1_40_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_40_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_41_0")]
            pub OVRP_1_41_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_41_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_42_0")]
            pub OVRP_1_42_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_42_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_43_0")]
            pub OVRP_1_43_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_43_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_44_0")]
            pub OVRP_1_44_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_44_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_45_0")]
            pub OVRP_1_45_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_45_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_46_0")]
            pub OVRP_1_46_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_46_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_47_0")]
            pub OVRP_1_47_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_47_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_48_0")]
            pub OVRP_1_48_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_48_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_49_0")]
            pub OVRP_1_49_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_49_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_50_0")]
            pub OVRP_1_50_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_50_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_51_0")]
            pub OVRP_1_51_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_51_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_52_0")]
            pub OVRP_1_52_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_52_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_53_0")]
            pub OVRP_1_53_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_53_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_54_0")]
            pub OVRP_1_54_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_54_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_55_0")]
            pub OVRP_1_55_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_55_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_55_1")]
            pub OVRP_1_55_1 = crate::GlobalNamespace::OVRPlugin_OVRP_1_55_1;
            #[cfg(feature = "OVRPlugin+OVRP_1_56_0")]
            pub OVRP_1_56_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_56_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_57_0")]
            pub OVRP_1_57_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_57_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_58_0")]
            pub OVRP_1_58_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_58_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_59_0")]
            pub OVRP_1_59_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_59_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_5_0")]
            pub OVRP_1_5_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_5_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_60_0")]
            pub OVRP_1_60_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_60_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_61_0")]
            pub OVRP_1_61_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_61_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_62_0")]
            pub OVRP_1_62_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_62_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_63_0")]
            pub OVRP_1_63_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_63_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_64_0")]
            pub OVRP_1_64_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_64_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_65_0")]
            pub OVRP_1_65_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_65_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_66_0")]
            pub OVRP_1_66_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_66_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_67_0")]
            pub OVRP_1_67_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_67_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_68_0")]
            pub OVRP_1_68_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_68_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_69_0")]
            pub OVRP_1_69_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_69_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_6_0")]
            pub OVRP_1_6_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_6_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_70_0")]
            pub OVRP_1_70_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_70_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_71_0")]
            pub OVRP_1_71_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_71_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_72_0")]
            pub OVRP_1_72_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_72_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_73_0")]
            pub OVRP_1_73_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_73_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_74_0")]
            pub OVRP_1_74_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_74_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_75_0")]
            pub OVRP_1_75_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_75_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_76_0")]
            pub OVRP_1_76_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_76_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_78_0")]
            pub OVRP_1_78_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_78_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_79_0")]
            pub OVRP_1_79_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_79_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_7_0")]
            pub OVRP_1_7_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_7_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_81_0")]
            pub OVRP_1_81_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_81_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_82_0")]
            pub OVRP_1_82_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_82_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_83_0")]
            pub OVRP_1_83_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_83_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_84_0")]
            pub OVRP_1_84_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_84_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_85_0")]
            pub OVRP_1_85_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_85_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_86_0")]
            pub OVRP_1_86_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_86_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_87_0")]
            pub OVRP_1_87_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_87_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_88_0")]
            pub OVRP_1_88_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_88_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_89_0")]
            pub OVRP_1_89_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_89_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_8_0")]
            pub OVRP_1_8_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_8_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_90_0")]
            pub OVRP_1_90_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_90_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_91_0")]
            pub OVRP_1_91_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_91_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_92_0")]
            pub OVRP_1_92_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_92_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_93_0")]
            pub OVRP_1_93_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_93_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_94_0")]
            pub OVRP_1_94_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_94_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_95_0")]
            pub OVRP_1_95_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_95_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_96_0")]
            pub OVRP_1_96_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_96_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_97_0")]
            pub OVRP_1_97_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_97_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_98_0")]
            pub OVRP_1_98_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_98_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_99_0")]
            pub OVRP_1_99_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_99_0;
            #[cfg(feature = "OVRPlugin+OVRP_1_9_0")]
            pub OVRP_1_9_0 = crate::GlobalNamespace::OVRPlugin_OVRP_1_9_0;
            #[cfg(feature = "OVRPlugin+OptionalBool")]
            pub OptionalBool = crate::GlobalNamespace::OVRPlugin_OptionalBool;
            #[cfg(feature = "OVRPlugin+OverlayFlag")]
            pub OverlayFlag = crate::GlobalNamespace::OVRPlugin_OverlayFlag;
            #[cfg(feature = "OVRPlugin+OverlayShape")]
            pub OverlayShape = crate::GlobalNamespace::OVRPlugin_OverlayShape;
            #[cfg(feature = "OVRPlugin+PassthroughCapabilities")]
            pub PassthroughCapabilities = crate::GlobalNamespace::OVRPlugin_PassthroughCapabilities;
            #[cfg(feature = "OVRPlugin+PassthroughCapabilityFields")]
            pub PassthroughCapabilityFields = crate::GlobalNamespace::OVRPlugin_PassthroughCapabilityFields;
            #[cfg(feature = "OVRPlugin+PassthroughCapabilityFlags")]
            pub PassthroughCapabilityFlags = crate::GlobalNamespace::OVRPlugin_PassthroughCapabilityFlags;
            #[cfg(feature = "OVRPlugin+PassthroughColorLutChannels")]
            pub PassthroughColorLutChannels = crate::GlobalNamespace::OVRPlugin_PassthroughColorLutChannels;
            #[cfg(feature = "OVRPlugin+PassthroughColorLutData")]
            pub PassthroughColorLutData = crate::GlobalNamespace::OVRPlugin_PassthroughColorLutData;
            #[cfg(feature = "OVRPlugin+PassthroughPreferenceFields")]
            pub PassthroughPreferenceFields = crate::GlobalNamespace::OVRPlugin_PassthroughPreferenceFields;
            #[cfg(feature = "OVRPlugin+PassthroughPreferenceFlags")]
            pub PassthroughPreferenceFlags = crate::GlobalNamespace::OVRPlugin_PassthroughPreferenceFlags;
            #[cfg(feature = "OVRPlugin+PassthroughPreferences")]
            pub PassthroughPreferences = crate::GlobalNamespace::OVRPlugin_PassthroughPreferences;
            #[cfg(feature = "OVRPlugin+PerfMetrics")]
            pub PerfMetrics = crate::GlobalNamespace::OVRPlugin_PerfMetrics;
            #[cfg(feature = "OVRPlugin+PinnedArray_1")]
            pub PinnedArray_1<T> = crate::GlobalNamespace::OVRPlugin_PinnedArray_1<T>;
            #[cfg(feature = "OVRPlugin+PlatformUI")]
            pub PlatformUI = crate::GlobalNamespace::OVRPlugin_PlatformUI;
            #[cfg(feature = "OVRPlugin+PolygonalBoundary2DInternal")]
            pub PolygonalBoundary2DInternal = crate::GlobalNamespace::OVRPlugin_PolygonalBoundary2DInternal;
            #[cfg(feature = "OVRPlugin+PoseStatef")]
            pub PoseStatef = crate::GlobalNamespace::OVRPlugin_PoseStatef;
            #[cfg(feature = "OVRPlugin+Posef")]
            pub Posef = crate::GlobalNamespace::OVRPlugin_Posef;
            #[cfg(feature = "OVRPlugin+ProcessorPerformanceLevel")]
            pub ProcessorPerformanceLevel = crate::GlobalNamespace::OVRPlugin_ProcessorPerformanceLevel;
            #[cfg(feature = "OVRPlugin+Qpl")]
            pub Qpl = crate::GlobalNamespace::OVRPlugin_Qpl;
            #[cfg(feature = "OVRPlugin+Quatf")]
            pub Quatf = crate::GlobalNamespace::OVRPlugin_Quatf;
            #[cfg(feature = "OVRPlugin+RecenterFlags")]
            pub RecenterFlags = crate::GlobalNamespace::OVRPlugin_RecenterFlags;
            #[cfg(feature = "OVRPlugin+Rectf")]
            pub Rectf = crate::GlobalNamespace::OVRPlugin_Rectf;
            #[cfg(feature = "OVRPlugin+RectfPair")]
            pub RectfPair = crate::GlobalNamespace::OVRPlugin_RectfPair;
            #[cfg(feature = "OVRPlugin+Recti")]
            pub Recti = crate::GlobalNamespace::OVRPlugin_Recti;
            #[cfg(feature = "OVRPlugin+RectiPair")]
            pub RectiPair = crate::GlobalNamespace::OVRPlugin_RectiPair;
            #[cfg(feature = "OVRPlugin+RenderModelFlags")]
            pub RenderModelFlags = crate::GlobalNamespace::OVRPlugin_RenderModelFlags;
            #[cfg(feature = "OVRPlugin+RenderModelProperties")]
            pub RenderModelProperties = crate::GlobalNamespace::OVRPlugin_RenderModelProperties;
            #[cfg(feature = "OVRPlugin+RenderModelPropertiesInternal")]
            pub RenderModelPropertiesInternal = crate::GlobalNamespace::OVRPlugin_RenderModelPropertiesInternal;
            #[cfg(feature = "OVRPlugin+Result")]
            pub Result = crate::GlobalNamespace::OVRPlugin_Result;
            #[cfg(feature = "OVRPlugin+RoomLayout")]
            pub RoomLayout = crate::GlobalNamespace::OVRPlugin_RoomLayout;
            #[cfg(feature = "OVRPlugin+RoomLayoutInternal")]
            pub RoomLayoutInternal = crate::GlobalNamespace::OVRPlugin_RoomLayoutInternal;
            #[cfg(feature = "OVRPlugin+SceneCaptureRequestInternal")]
            pub SceneCaptureRequestInternal = crate::GlobalNamespace::OVRPlugin_SceneCaptureRequestInternal;
            #[cfg(feature = "OVRPlugin+ShareSpacesGroupRecipientInfo")]
            pub ShareSpacesGroupRecipientInfo = crate::GlobalNamespace::OVRPlugin_ShareSpacesGroupRecipientInfo;
            #[cfg(feature = "OVRPlugin+ShareSpacesInfo")]
            pub ShareSpacesInfo = crate::GlobalNamespace::OVRPlugin_ShareSpacesInfo;
            #[cfg(feature = "OVRPlugin+ShareSpacesRecipientInfoBase")]
            pub ShareSpacesRecipientInfoBase = crate::GlobalNamespace::OVRPlugin_ShareSpacesRecipientInfoBase;
            #[cfg(feature = "OVRPlugin+ShareSpacesRecipientType")]
            pub ShareSpacesRecipientType = crate::GlobalNamespace::OVRPlugin_ShareSpacesRecipientType;
            #[cfg(feature = "OVRPlugin+Size3f")]
            pub Size3f = crate::GlobalNamespace::OVRPlugin_Size3f;
            #[cfg(feature = "OVRPlugin+Sizef")]
            pub Sizef = crate::GlobalNamespace::OVRPlugin_Sizef;
            #[cfg(feature = "OVRPlugin+Sizei")]
            pub Sizei = crate::GlobalNamespace::OVRPlugin_Sizei;
            #[cfg(feature = "OVRPlugin+Skeleton")]
            pub Skeleton = crate::GlobalNamespace::OVRPlugin_Skeleton;
            #[cfg(feature = "OVRPlugin+Skeleton2")]
            pub Skeleton2 = crate::GlobalNamespace::OVRPlugin_Skeleton2;
            #[cfg(feature = "OVRPlugin+Skeleton2Internal")]
            pub Skeleton2Internal = crate::GlobalNamespace::OVRPlugin_Skeleton2Internal;
            #[cfg(feature = "OVRPlugin+Skeleton3Internal")]
            pub Skeleton3Internal = crate::GlobalNamespace::OVRPlugin_Skeleton3Internal;
            #[cfg(feature = "OVRPlugin+SkeletonConstants")]
            pub SkeletonConstants = crate::GlobalNamespace::OVRPlugin_SkeletonConstants;
            #[cfg(feature = "OVRPlugin+SkeletonType")]
            pub SkeletonType = crate::GlobalNamespace::OVRPlugin_SkeletonType;
            #[cfg(feature = "OVRPlugin+SpaceComponentType")]
            pub SpaceComponentType = crate::GlobalNamespace::OVRPlugin_SpaceComponentType;
            #[cfg(feature = "OVRPlugin+SpaceContainerInternal")]
            pub SpaceContainerInternal = crate::GlobalNamespace::OVRPlugin_SpaceContainerInternal;
            #[cfg(feature = "OVRPlugin+SpaceDiscoveryFilterInfoComponents")]
            pub SpaceDiscoveryFilterInfoComponents = crate::GlobalNamespace::OVRPlugin_SpaceDiscoveryFilterInfoComponents;
            #[cfg(feature = "OVRPlugin+SpaceDiscoveryFilterInfoHeader")]
            pub SpaceDiscoveryFilterInfoHeader = crate::GlobalNamespace::OVRPlugin_SpaceDiscoveryFilterInfoHeader;
            #[cfg(feature = "OVRPlugin+SpaceDiscoveryFilterInfoIds")]
            pub SpaceDiscoveryFilterInfoIds = crate::GlobalNamespace::OVRPlugin_SpaceDiscoveryFilterInfoIds;
            #[cfg(feature = "OVRPlugin+SpaceDiscoveryFilterType")]
            pub SpaceDiscoveryFilterType = crate::GlobalNamespace::OVRPlugin_SpaceDiscoveryFilterType;
            #[cfg(feature = "OVRPlugin+SpaceDiscoveryInfo")]
            pub SpaceDiscoveryInfo = crate::GlobalNamespace::OVRPlugin_SpaceDiscoveryInfo;
            #[cfg(feature = "OVRPlugin+SpaceDiscoveryResult")]
            pub SpaceDiscoveryResult = crate::GlobalNamespace::OVRPlugin_SpaceDiscoveryResult;
            #[cfg(feature = "OVRPlugin+SpaceDiscoveryResults")]
            pub SpaceDiscoveryResults = crate::GlobalNamespace::OVRPlugin_SpaceDiscoveryResults;
            #[cfg(feature = "OVRPlugin+SpaceFilterInfoComponents")]
            pub SpaceFilterInfoComponents = crate::GlobalNamespace::OVRPlugin_SpaceFilterInfoComponents;
            #[cfg(feature = "OVRPlugin+SpaceFilterInfoIds")]
            pub SpaceFilterInfoIds = crate::GlobalNamespace::OVRPlugin_SpaceFilterInfoIds;
            #[cfg(feature = "OVRPlugin+SpaceFlags")]
            pub SpaceFlags = crate::GlobalNamespace::OVRPlugin_SpaceFlags;
            #[cfg(feature = "OVRPlugin+SpaceLocationFlags")]
            pub SpaceLocationFlags = crate::GlobalNamespace::OVRPlugin_SpaceLocationFlags;
            #[cfg(feature = "OVRPlugin+SpaceLocationf")]
            pub SpaceLocationf = crate::GlobalNamespace::OVRPlugin_SpaceLocationf;
            #[cfg(feature = "OVRPlugin+SpaceQueryActionType")]
            pub SpaceQueryActionType = crate::GlobalNamespace::OVRPlugin_SpaceQueryActionType;
            #[cfg(feature = "OVRPlugin+SpaceQueryFilterType")]
            pub SpaceQueryFilterType = crate::GlobalNamespace::OVRPlugin_SpaceQueryFilterType;
            #[cfg(feature = "OVRPlugin+SpaceQueryInfo")]
            pub SpaceQueryInfo = crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo;
            #[cfg(feature = "OVRPlugin+SpaceQueryInfo2")]
            pub SpaceQueryInfo2 = crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo2;
            #[cfg(feature = "OVRPlugin+SpaceQueryResult")]
            pub SpaceQueryResult = crate::GlobalNamespace::OVRPlugin_SpaceQueryResult;
            #[cfg(feature = "OVRPlugin+SpaceQueryType")]
            pub SpaceQueryType = crate::GlobalNamespace::OVRPlugin_SpaceQueryType;
            #[cfg(feature = "OVRPlugin+SpaceSemanticLabelInternal")]
            pub SpaceSemanticLabelInternal = crate::GlobalNamespace::OVRPlugin_SpaceSemanticLabelInternal;
            #[cfg(feature = "OVRPlugin+SpaceStorageLocation")]
            pub SpaceStorageLocation = crate::GlobalNamespace::OVRPlugin_SpaceStorageLocation;
            #[cfg(feature = "OVRPlugin+SpaceStoragePersistenceMode")]
            pub SpaceStoragePersistenceMode = crate::GlobalNamespace::OVRPlugin_SpaceStoragePersistenceMode;
            #[cfg(feature = "OVRPlugin+SpatialAnchorCreateInfo")]
            pub SpatialAnchorCreateInfo = crate::GlobalNamespace::OVRPlugin_SpatialAnchorCreateInfo;
            #[cfg(feature = "OVRPlugin+Step")]
            pub Step = crate::GlobalNamespace::OVRPlugin_Step;
            #[cfg(feature = "OVRPlugin+SystemHeadset")]
            pub SystemHeadset = crate::GlobalNamespace::OVRPlugin_SystemHeadset;
            #[cfg(feature = "OVRPlugin+SystemRegion")]
            pub SystemRegion = crate::GlobalNamespace::OVRPlugin_SystemRegion;
            #[cfg(feature = "OVRPlugin+TextureRectMatrixf")]
            pub TextureRectMatrixf = crate::GlobalNamespace::OVRPlugin_TextureRectMatrixf;
            #[cfg(feature = "OVRPlugin+TiledMultiResLevel")]
            pub TiledMultiResLevel = crate::GlobalNamespace::OVRPlugin_TiledMultiResLevel;
            #[cfg(feature = "OVRPlugin+TrackedKeyboardFlags")]
            pub TrackedKeyboardFlags = crate::GlobalNamespace::OVRPlugin_TrackedKeyboardFlags;
            #[cfg(feature = "OVRPlugin+TrackedKeyboardPresentationStyles")]
            pub TrackedKeyboardPresentationStyles = crate::GlobalNamespace::OVRPlugin_TrackedKeyboardPresentationStyles;
            #[cfg(feature = "OVRPlugin+TrackedKeyboardQueryFlags")]
            pub TrackedKeyboardQueryFlags = crate::GlobalNamespace::OVRPlugin_TrackedKeyboardQueryFlags;
            #[cfg(feature = "OVRPlugin+Tracker")]
            pub Tracker = crate::GlobalNamespace::OVRPlugin_Tracker;
            #[cfg(feature = "OVRPlugin+TrackingConfidence")]
            pub TrackingConfidence = crate::GlobalNamespace::OVRPlugin_TrackingConfidence;
            #[cfg(feature = "OVRPlugin+TrackingOrigin")]
            pub TrackingOrigin = crate::GlobalNamespace::OVRPlugin_TrackingOrigin;
            #[cfg(feature = "OVRPlugin+TriangleMeshInternal")]
            pub TriangleMeshInternal = crate::GlobalNamespace::OVRPlugin_TriangleMeshInternal;
            #[cfg(feature = "OVRPlugin+UnifiedConsent")]
            pub UnifiedConsent = crate::GlobalNamespace::OVRPlugin_UnifiedConsent;
            #[cfg(feature = "OVRPlugin+UnityOpenXR")]
            pub UnityOpenXR = crate::GlobalNamespace::OVRPlugin_UnityOpenXR;
            #[cfg(feature = "OVRPlugin+Vector2f")]
            pub Vector2f = crate::GlobalNamespace::OVRPlugin_Vector2f;
            #[cfg(feature = "OVRPlugin+Vector2i")]
            pub Vector2i = crate::GlobalNamespace::OVRPlugin_Vector2i;
            #[cfg(feature = "OVRPlugin+Vector3f")]
            pub Vector3f = crate::GlobalNamespace::OVRPlugin_Vector3f;
            #[cfg(feature = "OVRPlugin+Vector4f")]
            pub Vector4f = crate::GlobalNamespace::OVRPlugin_Vector4f;
            #[cfg(feature = "OVRPlugin+Vector4s")]
            pub Vector4s = crate::GlobalNamespace::OVRPlugin_Vector4s;
            #[cfg(feature = "OVRPlugin+VirtualKeyboardCreateInfo")]
            pub VirtualKeyboardCreateInfo = crate::GlobalNamespace::OVRPlugin_VirtualKeyboardCreateInfo;
            #[cfg(feature = "OVRPlugin+VirtualKeyboardInputInfo")]
            pub VirtualKeyboardInputInfo = crate::GlobalNamespace::OVRPlugin_VirtualKeyboardInputInfo;
            #[cfg(feature = "OVRPlugin+VirtualKeyboardInputSource")]
            pub VirtualKeyboardInputSource = crate::GlobalNamespace::OVRPlugin_VirtualKeyboardInputSource;
            #[cfg(feature = "OVRPlugin+VirtualKeyboardInputStateFlags")]
            pub VirtualKeyboardInputStateFlags = crate::GlobalNamespace::OVRPlugin_VirtualKeyboardInputStateFlags;
            #[cfg(feature = "OVRPlugin+VirtualKeyboardLocationInfo")]
            pub VirtualKeyboardLocationInfo = crate::GlobalNamespace::OVRPlugin_VirtualKeyboardLocationInfo;
            #[cfg(feature = "OVRPlugin+VirtualKeyboardLocationType")]
            pub VirtualKeyboardLocationType = crate::GlobalNamespace::OVRPlugin_VirtualKeyboardLocationType;
            #[cfg(feature = "OVRPlugin+VirtualKeyboardModelAnimationState")]
            pub VirtualKeyboardModelAnimationState = crate::GlobalNamespace::OVRPlugin_VirtualKeyboardModelAnimationState;
            #[cfg(feature = "OVRPlugin+VirtualKeyboardModelAnimationStateBufferProvider")]
            pub VirtualKeyboardModelAnimationStateBufferProvider = crate::GlobalNamespace::OVRPlugin_VirtualKeyboardModelAnimationStateBufferProvider;
            #[cfg(feature = "OVRPlugin+VirtualKeyboardModelAnimationStateHandler")]
            pub VirtualKeyboardModelAnimationStateHandler = crate::GlobalNamespace::OVRPlugin_VirtualKeyboardModelAnimationStateHandler;
            #[cfg(feature = "OVRPlugin+VirtualKeyboardModelAnimationStates")]
            pub VirtualKeyboardModelAnimationStates = crate::GlobalNamespace::OVRPlugin_VirtualKeyboardModelAnimationStates;
            #[cfg(feature = "OVRPlugin+VirtualKeyboardModelAnimationStatesInternal")]
            pub VirtualKeyboardModelAnimationStatesInternal = crate::GlobalNamespace::OVRPlugin_VirtualKeyboardModelAnimationStatesInternal;
            #[cfg(feature = "OVRPlugin+VirtualKeyboardModelVisibility")]
            pub VirtualKeyboardModelVisibility = crate::GlobalNamespace::OVRPlugin_VirtualKeyboardModelVisibility;
            #[cfg(feature = "OVRPlugin+VirtualKeyboardSpaceCreateInfo")]
            pub VirtualKeyboardSpaceCreateInfo = crate::GlobalNamespace::OVRPlugin_VirtualKeyboardSpaceCreateInfo;
            #[cfg(feature = "OVRPlugin+VirtualKeyboardTextureData")]
            pub VirtualKeyboardTextureData = crate::GlobalNamespace::OVRPlugin_VirtualKeyboardTextureData;
            #[cfg(feature = "OVRPlugin+VirtualKeyboardTextureIds")]
            pub VirtualKeyboardTextureIds = crate::GlobalNamespace::OVRPlugin_VirtualKeyboardTextureIds;
            #[cfg(feature = "OVRPlugin+VirtualKeyboardTextureIdsInternal")]
            pub VirtualKeyboardTextureIdsInternal = crate::GlobalNamespace::OVRPlugin_VirtualKeyboardTextureIdsInternal;
            #[cfg(feature = "OVRPlugin+XrApi")]
            pub XrApi = crate::GlobalNamespace::OVRPlugin_XrApi;
        }
        methods {
            static fn AddCustomMetadata(name: __il::Gc<__il::Il2CppString>, param: __il::Gc<__il::Il2CppString>) -> bool;
            static fn AddInsightPassthroughSurfaceGeometry(layerId: i32, meshHandle: u64, T_world_model: crate::UnityEngine::Matrix4x4, geometryInstanceHandle: __il::ByRefMut<u64>) -> bool;
            static fn AreControllerDrivenHandPosesNatural() -> bool;
            static fn AreHandPosesGeneratedByControllerData(stepId: crate::GlobalNamespace::OVRPlugin_Step, nodeId: crate::GlobalNamespace::OVRPlugin_Node) -> bool;
            static fn CalculateLayerDesc(shape: crate::GlobalNamespace::OVRPlugin_OverlayShape, layout: crate::GlobalNamespace::OVRPlugin_LayerLayout, textureSize: crate::GlobalNamespace::OVRPlugin_Sizei, mipLevels: i32, sampleCount: i32, format: crate::GlobalNamespace::OVRPlugin_EyeTextureFormat, layerFlags: i32) -> crate::GlobalNamespace::OVRPlugin_LayerDesc;
            static fn CancelFuture(future: u64) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ChangeVirtualKeyboardTextContext(textContext: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn CreateDynamicObjectTracker(tracker: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn CreateDynamicObjectTrackerAsync() -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_2<u64, crate::GlobalNamespace::OVRPlugin_Result>>;
            static fn CreateInsightTriangleMesh(layerId: i32, vertices: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, triangles: __il::Gc<__il::Il2CppArray<i32>>, meshHandle: __il::ByRefMut<u64>) -> bool;
            static fn CreatePassthroughColorLut(channels: crate::GlobalNamespace::OVRPlugin_PassthroughColorLutChannels, resolution: u32, data: crate::GlobalNamespace::OVRPlugin_PassthroughColorLutData, colorLut: __il::ByRefMut<u64>) -> bool;
            static fn CreateSpaceUser(spaceUserId: u64, spaceUserHandle: __il::ByRefMut<u64>) -> bool;
            static fn CreateSpatialAnchor(createInfo: crate::GlobalNamespace::OVRPlugin_SpatialAnchorCreateInfo, requestId: __il::ByRefMut<u64>) -> bool;
            static fn CreateVirtualKeyboard(createInfo: crate::GlobalNamespace::OVRPlugin_VirtualKeyboardCreateInfo) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn CreateVirtualKeyboardSpace(createInfo: crate::GlobalNamespace::OVRPlugin_VirtualKeyboardSpaceCreateInfo, keyboardSpace: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn DestroyDynamicObjectTracker(tracker: u64) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn DestroyInsightPassthroughGeometryInstance(geometryInstanceHandle: u64) -> bool;
            static fn DestroyInsightTriangleMesh(meshHandle: u64) -> bool;
            static fn DestroyPassthroughColorLut(colorLut: u64) -> bool;
            static fn DestroySpace(space: u64) -> bool;
            static fn DestroySpaceUser(spaceUserHandle: u64) -> bool;
            static fn DestroyVirtualKeyboard() -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn DiscoverSpaces(info: __il::ByRef<crate::GlobalNamespace::OVRPlugin_SpaceDiscoveryInfo>, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn EnqueueDestroyLayer(layerID: crate::System::IntPtr) -> bool;
            static fn EnqueueSetupLayer(desc: crate::GlobalNamespace::OVRPlugin_LayerDesc, compositionDepth: i32, layerID: crate::System::IntPtr) -> bool;
            static fn EnqueueSubmitLayer(onTop: bool, headLocked: bool, noDepthBufferTesting: bool, leftTexture: crate::System::IntPtr, rightTexture: crate::System::IntPtr, layerId: i32, frameIndex: i32, pose: crate::GlobalNamespace::OVRPlugin_Posef, scale: crate::GlobalNamespace::OVRPlugin_Vector3f, layerIndex: i32, shape: crate::GlobalNamespace::OVRPlugin_OverlayShape, overrideTextureRectMatrix: bool, textureRectMatrix: crate::GlobalNamespace::OVRPlugin_TextureRectMatrixf, overridePerLayerColorScaleAndOffset: bool, colorScale: crate::UnityEngine::Vector4, colorOffset: crate::UnityEngine::Vector4, expensiveSuperSample: bool, bicubic: bool, efficientSuperSample: bool, efficientSharpen: bool, expensiveSharpen: bool, hidden: bool, secureContent: bool, automaticFiltering: bool, premultipledAlpha: bool) -> bool;
            static fn EnumerateSpaceSupportedComponents_ByRefMut_Il2CppArray0(space: u64, numSupportedComponents: __il::ByRefMut<u32>, supportedComponents: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_SpaceComponentType>>) -> bool = "EnumerateSpaceSupportedComponents";
            static fn EnumerateSpaceSupportedComponents_u32_ByRefMut_Il2CppObject1(space: u64, capacityInput: u32, countOutput: __il::ByRefMut<u32>, buffer: __il::Gc<__il::Il2CppObject>) -> crate::GlobalNamespace::OVRPlugin_Result = "EnumerateSpaceSupportedComponents";
            static fn EraseSpace(space: u64, location: crate::GlobalNamespace::OVRPlugin_SpaceStorageLocation, requestId: __il::ByRefMut<u64>) -> bool;
            static fn EraseSpaceWithResult(space: u64, location: crate::GlobalNamespace::OVRPlugin_SpaceStorageLocation, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn EraseSpaces(spaceCount: u32, spaces: __il::Gc<__il::Il2CppObject>, uuidCount: u32, uuids: __il::Gc<__il::Il2CppObject>, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn GetActionStateBoolean(actionName: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<bool>) -> bool;
            static fn GetActionStateFloat(actionName: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<f32>) -> bool;
            static fn GetActionStatePose_ByRefMut0(actionName: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Posef>) -> bool = "GetActionStatePose";
            static fn GetActionStatePose_OVRPlugin_Hand_ByRefMut1(actionName: __il::Gc<__il::Il2CppString>, hand: crate::GlobalNamespace::OVRPlugin_Hand, result: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Posef>) -> bool = "GetActionStatePose";
            static fn GetActiveController() -> crate::GlobalNamespace::OVRPlugin_Controller;
            static fn GetAdaptiveGPUPerformanceScale() -> f32;
            static fn GetAppCpuStartToGpuEndTime() -> f32;
            static fn GetAppFramerate() -> f32;
            static fn GetAppPerfStats() -> crate::GlobalNamespace::OVRPlugin_AppPerfStats;
            static fn GetBodyState(stepId: crate::GlobalNamespace::OVRPlugin_Step, bodyState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_BodyState>) -> bool;
            static fn GetBodyState4(stepId: crate::GlobalNamespace::OVRPlugin_Step, jointSet: crate::GlobalNamespace::OVRPlugin_BodyJointSet, bodyState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_BodyState>) -> bool;
            static fn GetBoundaryConfigured() -> bool;
            static fn GetBoundaryDimensions(boundaryType: crate::GlobalNamespace::OVRPlugin_BoundaryType) -> crate::GlobalNamespace::OVRPlugin_Vector3f;
            static fn GetBoundaryGeometry(boundaryType: crate::GlobalNamespace::OVRPlugin_BoundaryType) -> crate::GlobalNamespace::OVRPlugin_BoundaryGeometry;
            static fn GetBoundaryGeometry2(boundaryType: crate::GlobalNamespace::OVRPlugin_BoundaryType, points: crate::System::IntPtr, pointsCount: __il::ByRefMut<i32>) -> bool;
            static fn GetBoundaryVisibility(boundaryVisibility: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_BoundaryVisibility>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn GetBoundaryVisible() -> bool;
            static fn GetConnectedControllers() -> crate::GlobalNamespace::OVRPlugin_Controller;
            static fn GetControllerHapticsDesc(controllerMask: u32) -> crate::GlobalNamespace::OVRPlugin_HapticsDesc;
            static fn GetControllerHapticsState(controllerMask: u32) -> crate::GlobalNamespace::OVRPlugin_HapticsState;
            static fn GetControllerIsInHand(stepId: crate::GlobalNamespace::OVRPlugin_Step, nodeId: crate::GlobalNamespace::OVRPlugin_Node) -> bool;
            static fn GetControllerSampleRateHz(controllerMask: crate::GlobalNamespace::OVRPlugin_Controller, sampleRateHz: __il::ByRefMut<f32>) -> bool;
            static fn GetControllerState(controllerMask: u32) -> crate::GlobalNamespace::OVRPlugin_ControllerState;
            static fn GetControllerState2(controllerMask: u32) -> crate::GlobalNamespace::OVRPlugin_ControllerState2;
            static fn GetControllerState4(controllerMask: u32) -> crate::GlobalNamespace::OVRPlugin_ControllerState4;
            static fn GetControllerState5(controllerMask: u32) -> crate::GlobalNamespace::OVRPlugin_ControllerState5;
            static fn GetControllerState6(controllerMask: u32) -> crate::GlobalNamespace::OVRPlugin_ControllerState6;
            static fn GetCurrentDetachedInteractionProfile(hand: crate::GlobalNamespace::OVRPlugin_Hand) -> crate::GlobalNamespace::OVRPlugin_InteractionProfile;
            static fn GetCurrentInteractionProfile(hand: crate::GlobalNamespace::OVRPlugin_Hand) -> crate::GlobalNamespace::OVRPlugin_InteractionProfile;
            static fn GetCurrentInteractionProfileName(hand: crate::GlobalNamespace::OVRPlugin_Hand) -> __il::Gc<__il::Il2CppString>;
            static fn GetCurrentTrackingTransformPose() -> crate::GlobalNamespace::OVRPlugin_Posef;
            static fn GetDesiredEyeTextureFormat() -> crate::GlobalNamespace::OVRPlugin_EyeTextureFormat;
            static fn GetDominantHand() -> crate::GlobalNamespace::OVRPlugin_Handedness;
            static fn GetDynamicObjectKeyboardSupported(value: __il::ByRefMut<bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn GetDynamicObjectTrackerSupported(value: __il::ByRefMut<bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn GetExternalCameraCount() -> i32;
            static fn GetEyeFrustum(eyeId: crate::GlobalNamespace::OVRPlugin_Eye) -> crate::GlobalNamespace::OVRPlugin_Frustumf;
            static fn GetEyeGazesState(stepId: crate::GlobalNamespace::OVRPlugin_Step, frameIndex: i32, eyeGazesState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_EyeGazesState>) -> bool;
            static fn GetEyeLayerRecommendedResolution(recommendedSize: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Sizei>) -> bool;
            static fn GetEyeRecommendedResolutionScale() -> f32;
            static fn GetEyeTextureSize(eyeId: crate::GlobalNamespace::OVRPlugin_Eye) -> crate::GlobalNamespace::OVRPlugin_Sizei;
            static fn GetFaceState(stepId: crate::GlobalNamespace::OVRPlugin_Step, frameIndex: i32, faceState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_FaceState>) -> bool;
            static fn GetFaceState2(stepId: crate::GlobalNamespace::OVRPlugin_Step, frameIndex: i32, faceState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_FaceState>) -> bool;
            static fn GetFaceStateInternal(stepId: crate::GlobalNamespace::OVRPlugin_Step, frameIndex: i32, faceState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_FaceState>) -> bool;
            static fn GetFaceVisemesState(stepId: crate::GlobalNamespace::OVRPlugin_Step, faceVisemesState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_FaceVisemesState>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn GetHandNodePoseStateLatency() -> f64;
            static fn GetHandState(stepId: crate::GlobalNamespace::OVRPlugin_Step, hand: crate::GlobalNamespace::OVRPlugin_Hand, handState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_HandState>) -> bool;
            static fn GetHandTrackingEnabled() -> bool;
            static fn GetHandTrackingState(stepId: crate::GlobalNamespace::OVRPlugin_Step, hand: crate::GlobalNamespace::OVRPlugin_Hand, handTrackingState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_HandTrackingState>) -> bool;
            static fn GetHeadPoseModifier(relativeRotation: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Quatf>, relativeTranslation: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Vector3f>) -> bool;
            static fn GetHmdColorDesc() -> crate::GlobalNamespace::OVRPlugin_ColorSpace;
            static fn GetInsightPassthroughInitializationState() -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn GetKeyboardState(stepId: crate::GlobalNamespace::OVRPlugin_Step, keyboardState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_KeyboardState>) -> bool;
            static fn GetLayerAndroidSurfaceObject(layerId: i32) -> crate::System::IntPtr;
            static fn GetLayerRecommendedResolution(layerId: i32, recommendedSize: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Sizei>) -> bool;
            static fn GetLayerTexture(layerId: i32, stage: i32, eyeId: crate::GlobalNamespace::OVRPlugin_Eye) -> crate::System::IntPtr;
            static fn GetLayerTextureStageCount(layerId: i32) -> i32;
            static fn GetLocalTrackingSpaceRecenterCount() -> i32;
            static fn GetMesh(meshType: crate::GlobalNamespace::OVRPlugin_MeshType, mesh: __il::ByRefMut<__il::Gc<crate::GlobalNamespace::OVRPlugin_Mesh>>) -> bool;
            static fn GetMixedRealityCameraInfo(cameraId: i32, cameraExtrinsics: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_CameraExtrinsics>, cameraIntrinsics: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_CameraIntrinsics>) -> bool;
            static fn GetNativeOpenXRInstance() -> u64;
            static fn GetNativeOpenXRSession() -> u64;
            static fn GetNodeAcceleration(nodeId: crate::GlobalNamespace::OVRPlugin_Node, stepId: crate::GlobalNamespace::OVRPlugin_Step) -> crate::GlobalNamespace::OVRPlugin_Vector3f;
            static fn GetNodeAngularAcceleration(nodeId: crate::GlobalNamespace::OVRPlugin_Node, stepId: crate::GlobalNamespace::OVRPlugin_Step) -> crate::GlobalNamespace::OVRPlugin_Vector3f;
            static fn GetNodeAngularVelocity(nodeId: crate::GlobalNamespace::OVRPlugin_Node, stepId: crate::GlobalNamespace::OVRPlugin_Step) -> crate::GlobalNamespace::OVRPlugin_Vector3f;
            static fn GetNodeFrustum2(nodeId: crate::GlobalNamespace::OVRPlugin_Node, frustum: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Frustumf2>) -> bool;
            static fn GetNodeOrientationTracked(nodeId: crate::GlobalNamespace::OVRPlugin_Node) -> bool;
            static fn GetNodeOrientationValid(nodeId: crate::GlobalNamespace::OVRPlugin_Node) -> bool;
            static fn GetNodePose(nodeId: crate::GlobalNamespace::OVRPlugin_Node, stepId: crate::GlobalNamespace::OVRPlugin_Step) -> crate::GlobalNamespace::OVRPlugin_Posef;
            static fn GetNodePoseStateAtTime(_cordl_time: f64, nodeId: crate::GlobalNamespace::OVRPlugin_Node) -> crate::GlobalNamespace::OVRPlugin_PoseStatef;
            static fn GetNodePoseStateImmediate(nodeId: crate::GlobalNamespace::OVRPlugin_Node) -> crate::GlobalNamespace::OVRPlugin_PoseStatef;
            static fn GetNodePoseStateRaw(nodeId: crate::GlobalNamespace::OVRPlugin_Node, stepId: crate::GlobalNamespace::OVRPlugin_Step) -> crate::GlobalNamespace::OVRPlugin_PoseStatef;
            static fn GetNodePositionTracked(nodeId: crate::GlobalNamespace::OVRPlugin_Node) -> bool;
            static fn GetNodePositionValid(nodeId: crate::GlobalNamespace::OVRPlugin_Node) -> bool;
            static fn GetNodePresent(nodeId: crate::GlobalNamespace::OVRPlugin_Node) -> bool;
            static fn GetNodeVelocity(nodeId: crate::GlobalNamespace::OVRPlugin_Node, stepId: crate::GlobalNamespace::OVRPlugin_Step) -> crate::GlobalNamespace::OVRPlugin_Vector3f;
            static fn GetPassthroughCapabilities(outCapabilities: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_PassthroughCapabilities>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn GetPassthroughCapabilityFlags() -> crate::GlobalNamespace::OVRPlugin_PassthroughCapabilityFlags;
            static fn GetPassthroughPreferences(preferences: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_PassthroughPreferences>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn GetPerfMetricsFloat(perfMetrics: crate::GlobalNamespace::OVRPlugin_PerfMetrics) -> crate::System::Nullable_1<f32>;
            static fn GetPerfMetricsInt(perfMetrics: crate::GlobalNamespace::OVRPlugin_PerfMetrics) -> crate::System::Nullable_1<i32>;
            static fn GetRenderModelPaths() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn GetRenderModelProperties(modelPath: __il::Gc<__il::Il2CppString>, modelProperties: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_RenderModelProperties>) -> bool;
            static fn GetSkeleton(skeletonType: crate::GlobalNamespace::OVRPlugin_SkeletonType, skeleton: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Skeleton>) -> bool;
            static fn GetSkeleton2(skeletonType: crate::GlobalNamespace::OVRPlugin_SkeletonType, skeleton: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Skeleton2>) -> bool;
            static fn GetSpaceBoundary2DCount(space: u64, count: __il::ByRefMut<i32>) -> bool;
            static fn GetSpaceBoundary2D_Allocator2(space: u64, allocator: crate::Unity::Collections::Allocator) -> crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector2> = "GetSpaceBoundary2D";
            static fn GetSpaceBoundary2D_ByRefMut3(space: u64, boundary: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>>) -> bool = "GetSpaceBoundary2D";
            static fn GetSpaceBoundary2D_NativeArray_1_0(space: u64, boundary: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector2>) -> bool = "GetSpaceBoundary2D";
            static fn GetSpaceBoundary2D_NativeArray_1_ByRefMut1(space: u64, boundary: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector2>, count: __il::ByRefMut<i32>) -> bool = "GetSpaceBoundary2D";
            static fn GetSpaceBoundingBox2D(space: u64, rect: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Rectf>) -> bool;
            static fn GetSpaceBoundingBox3D(space: u64, bounds: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Boundsf>) -> bool;
            static fn GetSpaceComponentStatus(space: u64, componentType: crate::GlobalNamespace::OVRPlugin_SpaceComponentType, enabled: __il::ByRefMut<bool>, changePending: __il::ByRefMut<bool>) -> bool;
            static fn GetSpaceComponentStatusInternal(space: u64, componentType: crate::GlobalNamespace::OVRPlugin_SpaceComponentType, enabled: __il::ByRefMut<bool>, changePending: __il::ByRefMut<bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn GetSpaceContainer(space: u64, containerUuids: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::System::Guid>>>) -> bool;
            static fn GetSpaceDynamicObjectData(space: u64, data: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_DynamicObjectData>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn GetSpaceRoomLayout(space: u64, roomLayout: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_RoomLayout>) -> bool;
            static fn GetSpaceSemanticLabels(space: u64, labels: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn GetSpaceSemanticLabelsNonAlloc(space: u64, buffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Il2CppChar>>>, length: __il::ByRefMut<i32>) -> bool;
            static fn GetSpaceTriangleMesh(space: u64, vertices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector3>, triangles: crate::Unity::Collections::NativeArray_1<i32>) -> bool;
            static fn GetSpaceTriangleMeshCounts(space: u64, vertexCount: __il::ByRefMut<i32>, triangleCount: __il::ByRefMut<i32>) -> bool;
            static fn GetSpaceUserId(spaceUserHandle: u64, spaceUserId: __il::ByRefMut<u64>) -> bool;
            static fn GetSpaceUuid(space: u64, uuid: __il::ByRefMut<crate::System::Guid>) -> bool;
            static fn GetSystemHeadsetType() -> crate::GlobalNamespace::OVRPlugin_SystemHeadset;
            static fn GetSystemHmd3DofModeEnabled() -> bool;
            static fn GetSystemKeyboardDescription(keyboardQueryFlags: crate::GlobalNamespace::OVRPlugin_TrackedKeyboardQueryFlags, keyboardDescription: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_KeyboardDescription>) -> bool;
            static fn GetTimeInSeconds() -> f64;
            static fn GetTrackerFrustum(trackerId: crate::GlobalNamespace::OVRPlugin_Tracker) -> crate::GlobalNamespace::OVRPlugin_Frustumf;
            static fn GetTrackerPose(trackerId: crate::GlobalNamespace::OVRPlugin_Tracker) -> crate::GlobalNamespace::OVRPlugin_Posef;
            static fn GetTrackingCalibratedOrigin() -> crate::GlobalNamespace::OVRPlugin_Posef;
            static fn GetTrackingOriginType() -> crate::GlobalNamespace::OVRPlugin_TrackingOrigin;
            static fn GetTrackingTransformRawPose() -> crate::GlobalNamespace::OVRPlugin_Posef;
            static fn GetTrackingTransformRelativePose(trackingOrigin: crate::GlobalNamespace::OVRPlugin_TrackingOrigin) -> crate::GlobalNamespace::OVRPlugin_Posef;
            static fn GetUseOverriddenExternalCameraFov(cameraId: i32) -> bool;
            static fn GetUseOverriddenExternalCameraStaticPose(cameraId: i32) -> bool;
            static fn GetVirtualKeyboardDirtyTextures(textureIds: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_VirtualKeyboardTextureIds>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn GetVirtualKeyboardModelAnimationStates_ByRefMut1(animationStates: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_VirtualKeyboardModelAnimationStates>) -> crate::GlobalNamespace::OVRPlugin_Result = "GetVirtualKeyboardModelAnimationStates";
            static fn GetVirtualKeyboardModelAnimationStates_OVRPlugin_VirtualKeyboardModelAnimationStateBufferProvider_OVRPlugin_VirtualKeyboardModelAnimationStateHandler0(bufferProvider: __il::Gc<crate::GlobalNamespace::OVRPlugin_VirtualKeyboardModelAnimationStateBufferProvider>, stateHandler: __il::Gc<crate::GlobalNamespace::OVRPlugin_VirtualKeyboardModelAnimationStateHandler>) -> crate::GlobalNamespace::OVRPlugin_Result = "GetVirtualKeyboardModelAnimationStates";
            static fn GetVirtualKeyboardScale(scale: __il::ByRefMut<f32>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn GetVirtualKeyboardTextureData(textureId: u64, textureData: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_VirtualKeyboardTextureData>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn GuidToUuidString(guid: crate::System::Guid) -> __il::Gc<__il::Il2CppString>;
            static fn InitializeInsightPassthrough() -> bool;
            static fn InitializeMixedReality() -> bool;
            static fn IsControllerDrivenHandPosesEnabled() -> bool;
            static fn IsInsightPassthroughInitialized() -> bool;
            static fn IsInsightPassthroughSupported() -> bool;
            static fn IsMixedRealityInitialized() -> bool;
            static fn IsMultimodalHandsControllersSupported() -> bool;
            static fn IsOrientationTracked(value: crate::GlobalNamespace::OVRPlugin_SpaceLocationFlags) -> bool;
            static fn IsOrientationValid(value: crate::GlobalNamespace::OVRPlugin_SpaceLocationFlags) -> bool;
            static fn IsPassthroughShape(shape: crate::GlobalNamespace::OVRPlugin_OverlayShape) -> bool;
            static fn IsPerfMetricsSupported(perfMetrics: crate::GlobalNamespace::OVRPlugin_PerfMetrics) -> bool;
            static fn IsPositionTracked(value: crate::GlobalNamespace::OVRPlugin_SpaceLocationFlags) -> bool;
            static fn IsPositionValid(value: crate::GlobalNamespace::OVRPlugin_SpaceLocationFlags) -> bool;
            static fn IsSuccess(result: crate::GlobalNamespace::OVRPlugin_Result) -> bool;
            static fn IsValidBone(bone: crate::GlobalNamespace::OVRPlugin_BoneId, skeletonType: crate::GlobalNamespace::OVRPlugin_SkeletonType) -> bool;
            static fn IsWideMotionModeHandPosesEnabled() -> bool;
            static fn LoadRenderModel(modelKey: u64) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn LocateSpace(space: u64, baseOrigin: crate::GlobalNamespace::OVRPlugin_TrackingOrigin) -> crate::GlobalNamespace::OVRPlugin_Posef;
            static fn OnEditorShutdown();
            static fn OverrideExternalCameraFov(cameraId: i32, useOverriddenFov: bool, fov: crate::GlobalNamespace::OVRPlugin_Fovf) -> bool;
            static fn OverrideExternalCameraStaticPose(cameraId: i32, useOverriddenPose: bool, poseInStageOrigin: crate::GlobalNamespace::OVRPlugin_Posef) -> bool;
            static fn PollEvent(eventDataBuffer: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_EventDataBuffer>) -> bool;
            static fn PollFuture(future: u64, state: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_FutureState>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn QuerySpaces(queryInfo: crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo, requestId: __il::ByRefMut<u64>) -> bool;
            static fn QuerySpaces2(queryInfo: crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo2, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn QuerySpacesWithResult(queryInfo: crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn RecenterTrackingOrigin(flags: crate::GlobalNamespace::OVRPlugin_RecenterFlags) -> bool;
            static fn RequestBodyTrackingFidelity(fidelity: crate::GlobalNamespace::OVRPlugin_BodyTrackingFidelity2) -> bool;
            static fn RequestBoundaryVisibility(boundaryVisibility: crate::GlobalNamespace::OVRPlugin_BoundaryVisibility) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn RequestSceneCapture(requestString: __il::Gc<__il::Il2CppString>, requestId: __il::ByRefMut<u64>) -> bool;
            static fn ResetAppPerfStats() -> bool;
            static fn ResetBodyTrackingCalibration() -> bool;
            static fn ResetDefaultExternalCamera() -> bool;
            static fn RetrieveSpaceDiscoveryResults(requestId: u64, results: __il::Gc<__il::Il2CppObject>, capacityInput: i32, countOutput: __il::ByRefMut<i32>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn RetrieveSpaceQueryResults_Allocator0(requestId: u64, results: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<crate::GlobalNamespace::OVRPlugin_SpaceQueryResult>>, allocator: crate::Unity::Collections::Allocator) -> bool = "RetrieveSpaceQueryResults";
            static fn RetrieveSpaceQueryResults_u64_ByRefMut1(requestId: u64, results: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_SpaceQueryResult>>>) -> bool = "RetrieveSpaceQueryResults";
            static fn SaveSpace(space: u64, location: crate::GlobalNamespace::OVRPlugin_SpaceStorageLocation, mode: crate::GlobalNamespace::OVRPlugin_SpaceStoragePersistenceMode, requestId: __il::ByRefMut<u64>) -> bool;
            static fn SaveSpaceList_Il2CppObject_u32_OVRPlugin_SpaceStorageLocation_ByRefMut1(spaces: __il::Gc<__il::Il2CppObject>, numSpaces: u32, location: crate::GlobalNamespace::OVRPlugin_SpaceStorageLocation, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result = "SaveSpaceList";
            static fn SaveSpaceList_NativeArray_1_OVRPlugin_SpaceStorageLocation_ByRefMut0(spaces: crate::Unity::Collections::NativeArray_1<u64>, location: crate::GlobalNamespace::OVRPlugin_SpaceStorageLocation, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result = "SaveSpaceList";
            static fn SaveSpaces(spaces: __il::Gc<__il::Il2CppObject>, count: i32, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn SendEvent(name: __il::Gc<__il::Il2CppString>, param: __il::Gc<__il::Il2CppString>, source: __il::Gc<__il::Il2CppString>) -> bool;
            static fn SendMicrogestureHint() -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn SendVirtualKeyboardInput(inputInfo: crate::GlobalNamespace::OVRPlugin_VirtualKeyboardInputInfo, interactorRootPose: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Posef>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn SetBoundaryVisible(value: bool) -> bool;
            static fn SetClientColorDesc(colorSpace: crate::GlobalNamespace::OVRPlugin_ColorSpace) -> bool;
            static fn SetColorScaleAndOffset(colorScale: crate::UnityEngine::Vector4, colorOffset: crate::UnityEngine::Vector4, applyToAllLayers: bool) -> bool;
            static fn SetControllerDrivenHandPoses(controllerDrivenHandPoses: bool) -> bool;
            static fn SetControllerDrivenHandPosesAreNatural(controllerDrivenHandPosesAreNatural: bool) -> bool;
            static fn SetControllerHaptics(controllerMask: u32, hapticsBuffer: crate::GlobalNamespace::OVRPlugin_HapticsBuffer) -> bool;
            static fn SetControllerHapticsAmplitudeEnvelope(controllerMask: crate::GlobalNamespace::OVRPlugin_Controller, hapticsVibration: crate::GlobalNamespace::OVRPlugin_HapticsAmplitudeEnvelopeVibration) -> bool;
            static fn SetControllerHapticsPcm(controllerMask: crate::GlobalNamespace::OVRPlugin_Controller, hapticsVibration: crate::GlobalNamespace::OVRPlugin_HapticsPcmVibration) -> bool;
            static fn SetControllerLocalizedVibration(controllerMask: crate::GlobalNamespace::OVRPlugin_Controller, hapticsLocationMask: crate::GlobalNamespace::OVRPlugin_HapticsLocation, frequency: f32, amplitude: f32) -> bool;
            static fn SetControllerVibration(controllerMask: u32, frequency: f32, amplitude: f32) -> bool;
            static fn SetDefaultExternalCamera(cameraName: __il::Gc<__il::Il2CppString>, cameraIntrinsics: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_CameraIntrinsics>, cameraExtrinsics: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_CameraExtrinsics>) -> bool;
            static fn SetDesiredEyeTextureFormat(value: crate::GlobalNamespace::OVRPlugin_EyeTextureFormat) -> bool;
            static fn SetDeveloperMode(active: crate::GlobalNamespace::OVRPlugin_Bool) -> bool;
            static fn SetDeveloperTelemetryConsent(consent: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn SetDynamicObjectTrackedClasses(tracker: u64, classes: crate::System::ReadOnlySpan_1<crate::GlobalNamespace::OVRPlugin_DynamicObjectClass>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn SetDynamicObjectTrackedClassesAsync(tracker: u64, classes: crate::System::ReadOnlySpan_1<crate::GlobalNamespace::OVRPlugin_DynamicObjectClass>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRPlugin_Result>>;
            static fn SetExternalCameraProperties(cameraName: __il::Gc<__il::Il2CppString>, cameraIntrinsics: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_CameraIntrinsics>, cameraExtrinsics: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_CameraExtrinsics>) -> bool;
            static fn SetExternalLayerDynresEnabled(enabled: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn SetEyeBufferSharpenType(sharpenType: crate::GlobalNamespace::OVRPlugin_LayerSharpenType) -> bool;
            static fn SetFaceTrackingVisemesEnabled(enabled: bool) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn SetHandNodePoseStateLatency(latencyInSeconds: f64) -> bool;
            static fn SetHandSkeletonVersion(skeletonVersion: crate::GlobalNamespace::OVRHandSkeletonVersion) -> bool;
            static fn SetHeadPoseModifier(relativeRotation: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Quatf>, relativeTranslation: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Vector3f>) -> bool;
            static fn SetInsightPassthroughKeyboardHandsIntensity(layerId: i32, intensity: crate::GlobalNamespace::OVRPlugin_InsightPassthroughKeyboardHandsIntensity) -> bool;
            static fn SetInsightPassthroughStyle_OVRPlugin_InsightPassthroughStyle1(layerId: i32, style: crate::GlobalNamespace::OVRPlugin_InsightPassthroughStyle) -> bool = "SetInsightPassthroughStyle";
            static fn SetInsightPassthroughStyle_OVRPlugin_InsightPassthroughStyle2_0(layerId: i32, style: crate::GlobalNamespace::OVRPlugin_InsightPassthroughStyle2) -> bool = "SetInsightPassthroughStyle";
            static fn SetKeyboardOverlayUV(uv: crate::GlobalNamespace::OVRPlugin_Vector2f) -> bool;
            static fn SetLogCallback2(logCallback: __il::Gc<crate::GlobalNamespace::OVRPlugin_LogCallback2DelegateType>);
            static fn SetMultimodalHandsControllersSupported(value: bool) -> bool;
            static fn SetSimultaneousHandsAndControllersEnabled(enabled: bool) -> bool;
            static fn SetSpaceComponentStatus(space: u64, componentType: crate::GlobalNamespace::OVRPlugin_SpaceComponentType, enable: bool, timeout: f64, requestId: __il::ByRefMut<u64>) -> bool;
            static fn SetTrackingCalibratedOrigin() -> bool;
            static fn SetTrackingOriginType(originType: crate::GlobalNamespace::OVRPlugin_TrackingOrigin) -> bool;
            static fn SetVirtualKeyboardModelVisibility(visibility: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_VirtualKeyboardModelVisibility>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn SetWideMotionModeHandPoses(wideMotionModeFusionHandPoses: bool) -> bool;
            static fn ShareSpaces_ByRef_ByRefMut2(info: __il::ByRef<crate::GlobalNamespace::OVRPlugin_ShareSpacesInfo>, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result = "ShareSpaces";
            static fn ShareSpaces_Il2CppObject_u32_Il2CppObject_u32_ByRefMut1(spaces: __il::Gc<__il::Il2CppObject>, numSpaces: u32, userHandles: __il::Gc<__il::Il2CppObject>, numUsers: u32, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result = "ShareSpaces";
            static fn ShareSpaces_NativeArray_1_NativeArray_1_ByRefMut0(spaces: crate::Unity::Collections::NativeArray_1<u64>, userHandles: crate::Unity::Collections::NativeArray_1<u64>, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result = "ShareSpaces";
            static fn ShowUI(ui: crate::GlobalNamespace::OVRPlugin_PlatformUI) -> bool;
            static fn ShutdownInsightPassthrough() -> bool;
            static fn ShutdownMixedReality() -> bool;
            static fn StartBodyTracking() -> bool;
            static fn StartBodyTracking2(jointSet: crate::GlobalNamespace::OVRPlugin_BodyJointSet) -> bool;
            static fn StartColocationSessionAdvertisement(info: crate::GlobalNamespace::OVRPlugin_ColocationSessionStartAdvertisementInfo, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn StartColocationSessionDiscovery(requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn StartEyeTracking() -> bool;
            static fn StartFaceTracking() -> bool;
            static fn StartFaceTracking2(requestedFaceTrackingDataSources: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_FaceTrackingDataSource>>) -> bool;
            static fn StartKeyboardTracking(trackedKeyboardId: u64) -> bool;
            static fn StopBodyTracking() -> bool;
            static fn StopColocationSessionAdvertisement(requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn StopColocationSessionDiscovery(requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn StopEyeTracking() -> bool;
            static fn StopFaceTracking() -> bool;
            static fn StopFaceTracking2() -> bool;
            static fn StopKeyboardTracking() -> bool;
            static fn SuggestBodyTrackingCalibrationOverride(calibrationInfo: crate::GlobalNamespace::OVRPlugin_BodyTrackingCalibrationInfo) -> bool;
            static fn SuggestVirtualKeyboardLocation(locationInfo: crate::GlobalNamespace::OVRPlugin_VirtualKeyboardLocationInfo) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn TestBoundaryNode(nodeId: crate::GlobalNamespace::OVRPlugin_Node, boundaryType: crate::GlobalNamespace::OVRPlugin_BoundaryType) -> crate::GlobalNamespace::OVRPlugin_BoundaryTestResult;
            static fn TestBoundaryPoint(point: crate::GlobalNamespace::OVRPlugin_Vector3f, boundaryType: crate::GlobalNamespace::OVRPlugin_BoundaryType) -> crate::GlobalNamespace::OVRPlugin_BoundaryTestResult;
            static fn ToBool(b: bool) -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn TriggerVibrationAction(actionName: __il::Gc<__il::Il2CppString>, hand: crate::GlobalNamespace::OVRPlugin_Hand, duration: f32, amplitude: f32) -> bool;
            static fn TryLocateSpace_ByRefMut1(space: u64, baseOrigin: crate::GlobalNamespace::OVRPlugin_TrackingOrigin, pose: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Posef>, locationFlags: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_SpaceLocationFlags>) -> bool = "TryLocateSpace";
            static fn TryLocateSpace_u64_OVRPlugin_TrackingOrigin_ByRefMut0(space: u64, baseOrigin: crate::GlobalNamespace::OVRPlugin_TrackingOrigin, pose: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Posef>) -> bool = "TryLocateSpace";
            static fn UpdateExternalCamera() -> bool;
            static fn UpdateInsightPassthroughGeometryTransform(geometryInstanceHandle: u64, transform: crate::UnityEngine::Matrix4x4) -> bool;
            static fn UpdateNodePhysicsPoses(frameIndex: i32, predictionSeconds: f64) -> bool;
            static fn UpdatePassthroughColorLut(colorLut: u64, data: crate::GlobalNamespace::OVRPlugin_PassthroughColorLutData) -> bool;
            static fn get_AsymmetricFovEnabled() -> bool;
            static fn get_EyeTextureArrayEnabled() -> bool;
            static fn get_HandSkeletonVersion() -> crate::GlobalNamespace::OVRHandSkeletonVersion;
            static fn get_audioInId() -> __il::Gc<__il::Il2CppString>;
            static fn get_audioOutId() -> __il::Gc<__il::Il2CppString>;
            static fn get_batteryLevel() -> f32;
            static fn get_batteryStatus() -> crate::GlobalNamespace::OVRPlugin_BatteryStatus;
            static fn get_batteryTemperature() -> f32;
            static fn get_bodyTrackingEnabled() -> bool;
            static fn get_bodyTrackingSupported() -> bool;
            static fn get_chromatic() -> bool;
            static fn get_cpuLevel() -> i32;
            static fn get_eyeDepth() -> f32;
            static fn get_eyeFovPremultipliedAlphaModeEnabled() -> bool;
            static fn get_eyeHeight() -> f32;
            static fn get_eyeTrackedFoveatedRenderingEnabled() -> bool;
            static fn get_eyeTrackedFoveatedRenderingSupported() -> bool;
            static fn get_eyeTrackingEnabled() -> bool;
            static fn get_eyeTrackingSupported() -> bool;
            static fn get_faceTracking2Enabled() -> bool;
            static fn get_faceTracking2Supported() -> bool;
            static fn get_faceTrackingEnabled() -> bool;
            static fn get_faceTrackingSupported() -> bool;
            static fn get_faceTrackingVisemesSupported() -> bool;
            static fn get_fixedFoveatedRenderingLevel() -> crate::GlobalNamespace::OVRPlugin_FixedFoveatedRenderingLevel;
            static fn get_fixedFoveatedRenderingSupported() -> bool;
            static fn get_foveatedRenderingLevel() -> crate::GlobalNamespace::OVRPlugin_FoveatedRenderingLevel;
            static fn get_foveatedRenderingSupported() -> bool;
            static fn get_gpuLevel() -> i32;
            static fn get_gpuUtilLevel() -> f32;
            static fn get_gpuUtilSupported() -> bool;
            static fn get_hasInputFocus() -> bool;
            static fn get_hasVrFocus() -> bool;
            static fn get_headphonesPresent() -> bool;
            static fn get_hmdPresent() -> bool;
            static fn get_initialized() -> bool;
            static fn get_ipd() -> f32;
            static fn get_latency() -> __il::Gc<__il::Il2CppString>;
            static fn get_localDimming() -> bool;
            static fn get_localDimmingSupported() -> bool;
            static fn get_monoscopic() -> bool;
            static fn get_nativeSDKVersion() -> __il::Gc<crate::System::Version>;
            static fn get_nativeXrApi() -> crate::GlobalNamespace::OVRPlugin_XrApi;
            static fn get_occlusionMesh() -> bool;
            static fn get_position() -> bool;
            static fn get_positionSupported() -> bool;
            static fn get_positionTracked() -> bool;
            static fn get_powerSaving() -> bool;
            static fn get_premultipliedAlphaLayersSupported() -> bool;
            static fn get_productName() -> __il::Gc<__il::Il2CppString>;
            static fn get_recommendedMSAALevel() -> i32;
            static fn get_rotation() -> bool;
            static fn get_shouldQuit() -> bool;
            static fn get_shouldRecenter() -> bool;
            static fn get_suggestedCpuPerfLevel() -> crate::GlobalNamespace::OVRPlugin_ProcessorPerformanceLevel;
            static fn get_suggestedGpuPerfLevel() -> crate::GlobalNamespace::OVRPlugin_ProcessorPerformanceLevel;
            static fn get_systemDisplayFrequenciesAvailable() -> __il::Gc<__il::Il2CppArray<f32>>;
            static fn get_systemDisplayFrequency() -> f32;
            static fn get_systemRegion() -> crate::GlobalNamespace::OVRPlugin_SystemRegion;
            static fn get_systemVolume() -> f32;
            static fn get_tiledMultiResLevel() -> crate::GlobalNamespace::OVRPlugin_TiledMultiResLevel;
            static fn get_tiledMultiResSupported() -> bool;
            static fn get_unpremultipliedAlphaLayersSupported() -> bool;
            static fn get_useDynamicFixedFoveatedRendering() -> bool;
            static fn get_useDynamicFoveatedRendering() -> bool;
            static fn get_useIPDInPositionTracking() -> bool;
            static fn get_userPresent() -> bool;
            static fn get_version() -> __il::Gc<crate::System::Version>;
            static fn get_vsyncCount() -> i32;
            static fn set_HandSkeletonVersion(value: crate::GlobalNamespace::OVRHandSkeletonVersion);
            static fn set_chromatic(value: bool);
            static fn set_cpuLevel(value: i32);
            static fn set_eyeDepth(value: f32);
            static fn set_eyeFovPremultipliedAlphaModeEnabled(value: bool);
            static fn set_eyeHeight(value: f32);
            static fn set_eyeTrackedFoveatedRenderingEnabled(value: bool);
            static fn set_fixedFoveatedRenderingLevel(value: crate::GlobalNamespace::OVRPlugin_FixedFoveatedRenderingLevel);
            static fn set_foveatedRenderingLevel(value: crate::GlobalNamespace::OVRPlugin_FoveatedRenderingLevel);
            static fn set_gpuLevel(value: i32);
            static fn set_ipd(value: f32);
            static fn set_localDimming(value: bool);
            static fn set_monoscopic(value: bool);
            static fn set_occlusionMesh(value: bool);
            static fn set_position(value: bool);
            static fn set_rotation(value: bool);
            static fn set_suggestedCpuPerfLevel(value: crate::GlobalNamespace::OVRPlugin_ProcessorPerformanceLevel);
            static fn set_suggestedGpuPerfLevel(value: crate::GlobalNamespace::OVRPlugin_ProcessorPerformanceLevel);
            static fn set_systemDisplayFrequency(value: f32);
            static fn set_tiledMultiResLevel(value: crate::GlobalNamespace::OVRPlugin_TiledMultiResLevel);
            static fn set_useDynamicFixedFoveatedRendering(value: bool);
            static fn set_useDynamicFoveatedRendering(value: bool);
            static fn set_useIPDInPositionTracking(value: bool);
            static fn set_vsyncCount(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+ActionTypes")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/ActionTypes")]
    enum OVRPlugin_ActionTypes: i32 {
        Boolean = 1i32,
        Float = 2i32,
        Vector2 = 3i32,
        Pose = 4i32,
        Vibration = 100i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+AppPerfFrameStats")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/AppPerfFrameStats", feature = "OVRPlugin+AppPerfFrameStats")]
    struct OVRPlugin_AppPerfFrameStats {
        fields {
            pub HmdVsyncIndex: i32,
            pub AppFrameIndex: i32,
            pub AppDroppedFrameCount: i32,
            pub AppMotionToPhotonLatency: f32,
            pub AppQueueAheadTime: f32,
            pub AppCpuElapsedTime: f32,
            pub AppGpuElapsedTime: f32,
            pub CompositorFrameIndex: i32,
            pub CompositorDroppedFrameCount: i32,
            pub CompositorLatency: f32,
            pub CompositorCpuElapsedTime: f32,
            pub CompositorGpuElapsedTime: f32,
            pub CompositorCpuStartToGpuEndElapsedTime: f32,
            pub CompositorGpuEndToVsyncElapsedTime: f32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+AppPerfStats")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/AppPerfStats", feature = "OVRPlugin+AppPerfStats")]
    struct OVRPlugin_AppPerfStats {
        fields {
            pub FrameStats: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_AppPerfFrameStats>>,
            pub FrameStatsCount: i32,
            pub AnyFrameStatsDropped: crate::GlobalNamespace::OVRPlugin_Bool,
            pub AdaptiveGpuPerformanceScale: f32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+BatteryStatus")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/BatteryStatus")]
    enum OVRPlugin_BatteryStatus: i32 {
        Charging = 0i32,
        Discharging = 1i32,
        Full = 2i32,
        NotCharging = 3i32,
        Unknown = 4i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+BlendFactor")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/BlendFactor")]
    enum OVRPlugin_BlendFactor: i32 {
        Zero = 0i32,
        One = 1i32,
        SrcAlpha = 2i32,
        OneMinusSrcAlpha = 3i32,
        DstAlpha = 4i32,
        OneMinusDstAlpha = 5i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+BodyJointLocation")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/BodyJointLocation", feature = "OVRPlugin+BodyJointLocation")]
    struct OVRPlugin_BodyJointLocation {
        fields {
            pub LocationFlags: crate::GlobalNamespace::OVRPlugin_SpaceLocationFlags,
            pub Pose: crate::GlobalNamespace::OVRPlugin_Posef,
        }
        methods {
            inst fn get_OrientationTracked() -> bool;
            inst fn get_OrientationValid() -> bool;
            inst fn get_PositionTracked() -> bool;
            inst fn get_PositionValid() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+BodyJointSet")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/BodyJointSet")]
    enum OVRPlugin_BodyJointSet: i32 {
        UpperBody = 0i32,
        FullBody = 1i32,
        None = -1i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+BodyState")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/BodyState", feature = "OVRPlugin+BodyState")]
    struct OVRPlugin_BodyState {
        fields {
            pub JointLocations: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_BodyJointLocation>>,
            pub Confidence: f32,
            pub SkeletonChangedCount: u32,
            pub Time: f64,
            pub JointSet: crate::GlobalNamespace::OVRPlugin_BodyJointSet,
            pub CalibrationStatus: crate::GlobalNamespace::OVRPlugin_BodyTrackingCalibrationState,
            pub Fidelity: crate::GlobalNamespace::OVRPlugin_BodyTrackingFidelity2,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+BodyState4Internal")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/BodyState4Internal", feature = "OVRPlugin+BodyState4Internal")]
    struct OVRPlugin_BodyState4Internal {
        fields {
            pub IsActive: crate::GlobalNamespace::OVRPlugin_Bool,
            pub Confidence: f32,
            pub SkeletonChangedCount: u32,
            pub Time: f64,
            pub JointLocation_0: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_1: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_2: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_3: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_4: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_5: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_6: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_7: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_8: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_9: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_10: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_11: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_12: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_13: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_14: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_15: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_16: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_17: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_18: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_19: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_20: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_21: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_22: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_23: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_24: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_25: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_26: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_27: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_28: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_29: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_30: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_31: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_32: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_33: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_34: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_35: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_36: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_37: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_38: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_39: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_40: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_41: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_42: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_43: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_44: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_45: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_46: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_47: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_48: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_49: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_50: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_51: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_52: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_53: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_54: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_55: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_56: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_57: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_58: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_59: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_60: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_61: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_62: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_63: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_64: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_65: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_66: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_67: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_68: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_69: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_70: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_71: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_72: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_73: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_74: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_75: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_76: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_77: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_78: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_79: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_80: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_81: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_82: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_83: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub CalibrationStatus: crate::GlobalNamespace::OVRPlugin_BodyTrackingCalibrationState,
            pub Fidelity: crate::GlobalNamespace::OVRPlugin_BodyTrackingFidelity2,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+BodyStateInternal")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/BodyStateInternal", feature = "OVRPlugin+BodyStateInternal")]
    struct OVRPlugin_BodyStateInternal {
        fields {
            pub IsActive: crate::GlobalNamespace::OVRPlugin_Bool,
            pub Confidence: f32,
            pub SkeletonChangedCount: u32,
            pub Time: f64,
            pub JointLocation_0: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_1: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_2: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_3: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_4: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_5: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_6: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_7: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_8: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_9: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_10: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_11: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_12: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_13: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_14: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_15: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_16: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_17: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_18: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_19: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_20: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_21: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_22: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_23: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_24: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_25: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_26: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_27: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_28: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_29: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_30: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_31: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_32: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_33: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_34: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_35: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_36: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_37: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_38: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_39: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_40: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_41: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_42: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_43: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_44: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_45: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_46: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_47: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_48: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_49: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_50: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_51: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_52: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_53: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_54: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_55: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_56: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_57: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_58: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_59: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_60: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_61: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_62: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_63: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_64: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_65: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_66: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_67: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_68: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
            pub JointLocation_69: crate::GlobalNamespace::OVRPlugin_BodyJointLocation,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+BodyTrackingCalibrationInfo")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/BodyTrackingCalibrationInfo", feature = "OVRPlugin+BodyTrackingCalibrationInfo")]
    struct OVRPlugin_BodyTrackingCalibrationInfo {
        fields {
            pub BodyHeight: f32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+BodyTrackingCalibrationState")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/BodyTrackingCalibrationState")]
    enum OVRPlugin_BodyTrackingCalibrationState: i32 {
        Valid = 1i32,
        Calibrating = 2i32,
        Invalid = 3i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+BodyTrackingFidelity2")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/BodyTrackingFidelity2")]
    enum OVRPlugin_BodyTrackingFidelity2: i32 {
        Low = 1i32,
        High = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Bone")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Bone", feature = "OVRPlugin+Bone")]
    struct OVRPlugin_Bone {
        fields {
            pub Id: crate::GlobalNamespace::OVRPlugin_BoneId,
            pub ParentBoneIndex: i16,
            pub Pose: crate::GlobalNamespace::OVRPlugin_Posef,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+BoneCapsule")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/BoneCapsule", feature = "OVRPlugin+BoneCapsule")]
    struct OVRPlugin_BoneCapsule {
        fields {
            pub BoneIndex: i16,
            pub StartPoint: crate::GlobalNamespace::OVRPlugin_Vector3f,
            pub EndPoint: crate::GlobalNamespace::OVRPlugin_Vector3f,
            pub Radius: f32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+BoneId")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/BoneId")]
    enum OVRPlugin_BoneId: i32 {
        Body_Root = 0i32,
        Body_Hips = 1i32,
        Body_SpineLower = 2i32,
        Body_SpineMiddle = 3i32,
        Body_SpineUpper = 4i32,
        Body_Chest = 5i32,
        Body_Neck = 6i32,
        Body_Head = 7i32,
        Body_LeftShoulder = 8i32,
        Body_LeftScapula = 9i32,
        Body_LeftArmUpper = 10i32,
        Body_LeftArmLower = 11i32,
        Body_LeftHandWristTwist = 12i32,
        Body_RightShoulder = 13i32,
        Body_RightScapula = 14i32,
        Body_RightArmUpper = 15i32,
        Body_RightArmLower = 16i32,
        Body_RightHandWristTwist = 17i32,
        Body_LeftHandPalm = 18i32,
        Body_LeftHandWrist = 19i32,
        Body_LeftHandThumbMetacarpal = 20i32,
        Body_LeftHandThumbProximal = 21i32,
        Body_LeftHandThumbDistal = 22i32,
        Body_LeftHandThumbTip = 23i32,
        Body_LeftHandIndexMetacarpal = 24i32,
        Body_LeftHandIndexProximal = 25i32,
        Body_LeftHandIndexIntermediate = 26i32,
        Body_LeftHandIndexDistal = 27i32,
        Body_LeftHandIndexTip = 28i32,
        Body_LeftHandMiddleMetacarpal = 29i32,
        Body_LeftHandMiddleProximal = 30i32,
        Body_LeftHandMiddleIntermediate = 31i32,
        Body_LeftHandMiddleDistal = 32i32,
        Body_LeftHandMiddleTip = 33i32,
        Body_LeftHandRingMetacarpal = 34i32,
        Body_LeftHandRingProximal = 35i32,
        Body_LeftHandRingIntermediate = 36i32,
        Body_LeftHandRingDistal = 37i32,
        Body_LeftHandRingTip = 38i32,
        Body_LeftHandLittleMetacarpal = 39i32,
        Body_LeftHandLittleProximal = 40i32,
        Body_LeftHandLittleIntermediate = 41i32,
        Body_LeftHandLittleDistal = 42i32,
        Body_LeftHandLittleTip = 43i32,
        Body_RightHandPalm = 44i32,
        Body_RightHandWrist = 45i32,
        Body_RightHandThumbMetacarpal = 46i32,
        Body_RightHandThumbProximal = 47i32,
        Body_RightHandThumbDistal = 48i32,
        Body_RightHandThumbTip = 49i32,
        Body_RightHandIndexMetacarpal = 50i32,
        Body_RightHandIndexProximal = 51i32,
        Body_RightHandIndexIntermediate = 52i32,
        Body_RightHandIndexDistal = 53i32,
        Body_RightHandIndexTip = 54i32,
        Body_RightHandMiddleMetacarpal = 55i32,
        Body_RightHandMiddleProximal = 56i32,
        Body_RightHandMiddleIntermediate = 57i32,
        Body_RightHandMiddleDistal = 58i32,
        Body_RightHandMiddleTip = 59i32,
        Body_RightHandRingMetacarpal = 60i32,
        Body_RightHandRingProximal = 61i32,
        Body_RightHandRingIntermediate = 62i32,
        Body_RightHandRingDistal = 63i32,
        Body_RightHandRingTip = 64i32,
        Body_RightHandLittleMetacarpal = 65i32,
        Body_RightHandLittleProximal = 66i32,
        Body_RightHandLittleIntermediate = 67i32,
        Body_RightHandLittleDistal = 68i32,
        Body_RightHandLittleTip = 69i32,
        Body_End = 70i32,
        FullBody_LeftLowerLeg = 71i32,
        FullBody_LeftFootAnkleTwist = 72i32,
        FullBody_LeftFootAnkle = 73i32,
        FullBody_LeftFootSubtalar = 74i32,
        FullBody_LeftFootTransverse = 75i32,
        FullBody_LeftFootBall = 76i32,
        FullBody_RightUpperLeg = 77i32,
        FullBody_RightLowerLeg = 78i32,
        FullBody_RightFootAnkleTwist = 79i32,
        FullBody_RightFootAnkle = 80i32,
        FullBody_RightFootSubtalar = 81i32,
        FullBody_RightFootTransverse = 82i32,
        FullBody_RightFootBall = 83i32,
        FullBody_End = 84i32,
        FullBody_Invalid = 85i32,
        Invalid = -1i32,
        ;
        Body_Start = Body_Root,
        FullBody_Root = Body_Root,
        FullBody_Start = Body_Root,
        Hand_Start = Body_Root,
        Hand_WristRoot = Body_Root,
        XRHand_Palm = Body_Root,
        XRHand_Start = Body_Root,
        FullBody_Hips = Body_Hips,
        Hand_ForearmStub = Body_Hips,
        XRHand_Wrist = Body_Hips,
        FullBody_SpineLower = Body_SpineLower,
        Hand_Thumb0 = Body_SpineLower,
        XRHand_ThumbMetacarpal = Body_SpineLower,
        FullBody_SpineMiddle = Body_SpineMiddle,
        Hand_Thumb1 = Body_SpineMiddle,
        XRHand_ThumbProximal = Body_SpineMiddle,
        FullBody_SpineUpper = Body_SpineUpper,
        Hand_Thumb2 = Body_SpineUpper,
        XRHand_ThumbDistal = Body_SpineUpper,
        FullBody_Chest = Body_Chest,
        Hand_Thumb3 = Body_Chest,
        XRHand_ThumbTip = Body_Chest,
        FullBody_Neck = Body_Neck,
        Hand_Index1 = Body_Neck,
        XRHand_IndexMetacarpal = Body_Neck,
        FullBody_Head = Body_Head,
        Hand_Index2 = Body_Head,
        XRHand_IndexProximal = Body_Head,
        FullBody_LeftShoulder = Body_LeftShoulder,
        Hand_Index3 = Body_LeftShoulder,
        XRHand_IndexIntermediate = Body_LeftShoulder,
        FullBody_LeftScapula = Body_LeftScapula,
        Hand_Middle1 = Body_LeftScapula,
        XRHand_IndexDistal = Body_LeftScapula,
        FullBody_LeftArmUpper = Body_LeftArmUpper,
        Hand_Middle2 = Body_LeftArmUpper,
        XRHand_IndexTip = Body_LeftArmUpper,
        FullBody_LeftArmLower = Body_LeftArmLower,
        Hand_Middle3 = Body_LeftArmLower,
        XRHand_MiddleMetacarpal = Body_LeftArmLower,
        FullBody_LeftHandWristTwist = Body_LeftHandWristTwist,
        Hand_Ring1 = Body_LeftHandWristTwist,
        XRHand_MiddleProximal = Body_LeftHandWristTwist,
        FullBody_RightShoulder = Body_RightShoulder,
        Hand_Ring2 = Body_RightShoulder,
        XRHand_MiddleIntermediate = Body_RightShoulder,
        FullBody_RightScapula = Body_RightScapula,
        Hand_Ring3 = Body_RightScapula,
        XRHand_MiddleDistal = Body_RightScapula,
        FullBody_RightArmUpper = Body_RightArmUpper,
        Hand_Pinky0 = Body_RightArmUpper,
        XRHand_MiddleTip = Body_RightArmUpper,
        FullBody_RightArmLower = Body_RightArmLower,
        Hand_Pinky1 = Body_RightArmLower,
        XRHand_RingMetacarpal = Body_RightArmLower,
        FullBody_RightHandWristTwist = Body_RightHandWristTwist,
        Hand_Pinky2 = Body_RightHandWristTwist,
        XRHand_RingProximal = Body_RightHandWristTwist,
        FullBody_LeftHandPalm = Body_LeftHandPalm,
        Hand_Pinky3 = Body_LeftHandPalm,
        XRHand_RingIntermediate = Body_LeftHandPalm,
        FullBody_LeftHandWrist = Body_LeftHandWrist,
        Hand_MaxSkinnable = Body_LeftHandWrist,
        Hand_ThumbTip = Body_LeftHandWrist,
        XRHand_RingDistal = Body_LeftHandWrist,
        FullBody_LeftHandThumbMetacarpal = Body_LeftHandThumbMetacarpal,
        Hand_IndexTip = Body_LeftHandThumbMetacarpal,
        XRHand_RingTip = Body_LeftHandThumbMetacarpal,
        FullBody_LeftHandThumbProximal = Body_LeftHandThumbProximal,
        Hand_MiddleTip = Body_LeftHandThumbProximal,
        XRHand_LittleMetacarpal = Body_LeftHandThumbProximal,
        FullBody_LeftHandThumbDistal = Body_LeftHandThumbDistal,
        Hand_RingTip = Body_LeftHandThumbDistal,
        XRHand_LittleProximal = Body_LeftHandThumbDistal,
        FullBody_LeftHandThumbTip = Body_LeftHandThumbTip,
        Hand_PinkyTip = Body_LeftHandThumbTip,
        XRHand_LittleIntermediate = Body_LeftHandThumbTip,
        FullBody_LeftHandIndexMetacarpal = Body_LeftHandIndexMetacarpal,
        Hand_End = Body_LeftHandIndexMetacarpal,
        XRHand_LittleDistal = Body_LeftHandIndexMetacarpal,
        FullBody_LeftHandIndexProximal = Body_LeftHandIndexProximal,
        XRHand_LittleTip = Body_LeftHandIndexProximal,
        FullBody_LeftHandIndexIntermediate = Body_LeftHandIndexIntermediate,
        XRHand_End = Body_LeftHandIndexIntermediate,
        XRHand_Max = Body_LeftHandIndexIntermediate,
        FullBody_LeftHandIndexDistal = Body_LeftHandIndexDistal,
        FullBody_LeftHandIndexTip = Body_LeftHandIndexTip,
        FullBody_LeftHandMiddleMetacarpal = Body_LeftHandMiddleMetacarpal,
        FullBody_LeftHandMiddleProximal = Body_LeftHandMiddleProximal,
        FullBody_LeftHandMiddleIntermediate = Body_LeftHandMiddleIntermediate,
        FullBody_LeftHandMiddleDistal = Body_LeftHandMiddleDistal,
        FullBody_LeftHandMiddleTip = Body_LeftHandMiddleTip,
        FullBody_LeftHandRingMetacarpal = Body_LeftHandRingMetacarpal,
        FullBody_LeftHandRingProximal = Body_LeftHandRingProximal,
        FullBody_LeftHandRingIntermediate = Body_LeftHandRingIntermediate,
        FullBody_LeftHandRingDistal = Body_LeftHandRingDistal,
        FullBody_LeftHandRingTip = Body_LeftHandRingTip,
        FullBody_LeftHandLittleMetacarpal = Body_LeftHandLittleMetacarpal,
        FullBody_LeftHandLittleProximal = Body_LeftHandLittleProximal,
        FullBody_LeftHandLittleIntermediate = Body_LeftHandLittleIntermediate,
        FullBody_LeftHandLittleDistal = Body_LeftHandLittleDistal,
        FullBody_LeftHandLittleTip = Body_LeftHandLittleTip,
        FullBody_RightHandPalm = Body_RightHandPalm,
        FullBody_RightHandWrist = Body_RightHandWrist,
        FullBody_RightHandThumbMetacarpal = Body_RightHandThumbMetacarpal,
        FullBody_RightHandThumbProximal = Body_RightHandThumbProximal,
        FullBody_RightHandThumbDistal = Body_RightHandThumbDistal,
        FullBody_RightHandThumbTip = Body_RightHandThumbTip,
        FullBody_RightHandIndexMetacarpal = Body_RightHandIndexMetacarpal,
        FullBody_RightHandIndexProximal = Body_RightHandIndexProximal,
        FullBody_RightHandIndexIntermediate = Body_RightHandIndexIntermediate,
        FullBody_RightHandIndexDistal = Body_RightHandIndexDistal,
        FullBody_RightHandIndexTip = Body_RightHandIndexTip,
        FullBody_RightHandMiddleMetacarpal = Body_RightHandMiddleMetacarpal,
        FullBody_RightHandMiddleProximal = Body_RightHandMiddleProximal,
        FullBody_RightHandMiddleIntermediate = Body_RightHandMiddleIntermediate,
        FullBody_RightHandMiddleDistal = Body_RightHandMiddleDistal,
        FullBody_RightHandMiddleTip = Body_RightHandMiddleTip,
        FullBody_RightHandRingMetacarpal = Body_RightHandRingMetacarpal,
        FullBody_RightHandRingProximal = Body_RightHandRingProximal,
        FullBody_RightHandRingIntermediate = Body_RightHandRingIntermediate,
        FullBody_RightHandRingDistal = Body_RightHandRingDistal,
        FullBody_RightHandRingTip = Body_RightHandRingTip,
        FullBody_RightHandLittleMetacarpal = Body_RightHandLittleMetacarpal,
        FullBody_RightHandLittleProximal = Body_RightHandLittleProximal,
        FullBody_RightHandLittleIntermediate = Body_RightHandLittleIntermediate,
        FullBody_RightHandLittleDistal = Body_RightHandLittleDistal,
        FullBody_RightHandLittleTip = Body_RightHandLittleTip,
        FullBody_LeftUpperLeg = Body_End,
        Max = FullBody_End,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Bool")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Bool")]
    enum OVRPlugin_Bool: i32 {
        False = 0i32,
        True = 1i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+BoundaryGeometry")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/BoundaryGeometry", feature = "OVRPlugin+BoundaryGeometry")]
    struct OVRPlugin_BoundaryGeometry {
        fields {
            pub BoundaryType: crate::GlobalNamespace::OVRPlugin_BoundaryType,
            pub Points: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_Vector3f>>,
            pub PointsCount: i32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+BoundaryTestResult")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/BoundaryTestResult", feature = "OVRPlugin+BoundaryTestResult")]
    struct OVRPlugin_BoundaryTestResult {
        fields {
            pub IsTriggering: crate::GlobalNamespace::OVRPlugin_Bool,
            pub ClosestDistance: f32,
            pub ClosestPoint: crate::GlobalNamespace::OVRPlugin_Vector3f,
            pub ClosestPointNormal: crate::GlobalNamespace::OVRPlugin_Vector3f,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+BoundaryType")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/BoundaryType")]
    enum OVRPlugin_BoundaryType: i32 {
        OuterBoundary = 1i32,
        PlayArea = 256i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+BoundaryVisibility")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/BoundaryVisibility")]
    enum OVRPlugin_BoundaryVisibility: i32 {
        NotSuppressed = 1i32,
        Suppressed = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Boundsf")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Boundsf", feature = "OVRPlugin+Boundsf")]
    struct OVRPlugin_Boundsf {
        fields {
            pub Pos: crate::GlobalNamespace::OVRPlugin_Vector3f,
            pub Size: crate::GlobalNamespace::OVRPlugin_Size3f,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+CameraAnchorType")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/CameraAnchorType")]
    enum OVRPlugin_CameraAnchorType: i32 {
        CameraAnchorType_PreDefined = 0i32,
        CameraAnchorType_Custom = 1i32,
        CameraAnchorType_Count = 2i32,
        CameraAnchorType_EnumSize = 2147483647i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+CameraDevice")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/CameraDevice")]
    enum OVRPlugin_CameraDevice: i32 {
        None = 0i32,
        WebCamera0 = 100i32,
        WebCamera1 = 101i32,
        ZEDCamera = 300i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+CameraDeviceDepthQuality")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/CameraDeviceDepthQuality")]
    enum OVRPlugin_CameraDeviceDepthQuality: i32 {
        Low = 0i32,
        Medium = 1i32,
        High = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+CameraDeviceDepthSensingMode")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/CameraDeviceDepthSensingMode")]
    enum OVRPlugin_CameraDeviceDepthSensingMode: i32 {
        Standard = 0i32,
        Fill = 1i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+CameraDeviceIntrinsicsParameters")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/CameraDeviceIntrinsicsParameters", feature = "OVRPlugin+CameraDeviceIntrinsicsParameters")]
    struct OVRPlugin_CameraDeviceIntrinsicsParameters {
        fields {
            pub fx: f32,
            pub fy: f32,
            pub cx: f32,
            pub cy: f32,
            pub disto0: f64,
            pub disto1: f64,
            pub disto2: f64,
            pub disto3: f64,
            pub disto4: f64,
            pub v_fov: f32,
            pub h_fov: f32,
            pub d_fov: f32,
            pub w: i32,
            pub h: i32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+CameraExtrinsics")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/CameraExtrinsics", feature = "OVRPlugin+CameraExtrinsics")]
    struct OVRPlugin_CameraExtrinsics {
        fields {
            pub IsValid: crate::GlobalNamespace::OVRPlugin_Bool,
            pub LastChangedTimeSeconds: f64,
            pub CameraStatusData: crate::GlobalNamespace::OVRPlugin_CameraStatus,
            pub AttachedToNode: crate::GlobalNamespace::OVRPlugin_Node,
            pub RelativePose: crate::GlobalNamespace::OVRPlugin_Posef,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+CameraIntrinsics")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/CameraIntrinsics", feature = "OVRPlugin+CameraIntrinsics")]
    struct OVRPlugin_CameraIntrinsics {
        fields {
            pub IsValid: crate::GlobalNamespace::OVRPlugin_Bool,
            pub LastChangedTimeSeconds: f64,
            pub FOVPort: crate::GlobalNamespace::OVRPlugin_Fovf,
            pub VirtualNearPlaneDistanceMeters: f32,
            pub VirtualFarPlaneDistanceMeters: f32,
            pub ImageSensorPixelResolution: crate::GlobalNamespace::OVRPlugin_Sizei,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+CameraStatus")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/CameraStatus")]
    enum OVRPlugin_CameraStatus: i32 {
        CameraStatus_None = 0i32,
        CameraStatus_Connected = 1i32,
        CameraStatus_Calibrating = 2i32,
        CameraStatus_CalibrationFailed = 3i32,
        CameraStatus_Calibrated = 4i32,
        CameraStatus_ThirdPerson = 5i32,
        CameraStatus_EnumSize = 2147483647i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+ColocationSessionStartAdvertisementInfo")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/ColocationSessionStartAdvertisementInfo", feature = "OVRPlugin+ColocationSessionStartAdvertisementInfo")]
    struct OVRPlugin_ColocationSessionStartAdvertisementInfo {
        fields {
            pub PeerMetadataCount: u32,
            pub GroupMetadata: __il::Gc<__il::Il2CppObject>,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+ColorSpace")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/ColorSpace")]
    enum OVRPlugin_ColorSpace: i32 {
        Unknown = 0i32,
        Unmanaged = 1i32,
        Rec_2020 = 2i32,
        Rec_709 = 3i32,
        Rift_CV1 = 4i32,
        Rift_S = 5i32,
        Quest = 6i32,
        P3 = 7i32,
        Adobe_RGB = 8i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Colorf")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Colorf", feature = "OVRPlugin+Colorf")]
    struct OVRPlugin_Colorf {
        fields {
            pub r: f32,
            pub g: f32,
            pub b: f32,
            pub a: f32,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Controller")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Controller")]
    enum OVRPlugin_Controller: i32 {
        None = 0i32,
        LTouch = 1i32,
        RTouch = 2i32,
        Touch = 3i32,
        Remote = 4i32,
        Gamepad = 16i32,
        LHand = 32i32,
        RHand = 64i32,
        Hands = 96i32,
        Active = -2147483648i32,
        All = -1i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+ControllerState")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/ControllerState", feature = "OVRPlugin+ControllerState")]
    struct OVRPlugin_ControllerState {
        fields {
            pub ConnectedControllers: u32,
            pub Buttons: u32,
            pub Touches: u32,
            pub NearTouches: u32,
            pub LIndexTrigger: f32,
            pub RIndexTrigger: f32,
            pub LHandTrigger: f32,
            pub RHandTrigger: f32,
            pub LThumbstick: crate::GlobalNamespace::OVRPlugin_Vector2f,
            pub RThumbstick: crate::GlobalNamespace::OVRPlugin_Vector2f,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+ControllerState2")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/ControllerState2", feature = "OVRPlugin+ControllerState2")]
    struct OVRPlugin_ControllerState2 {
        fields {
            pub ConnectedControllers: u32,
            pub Buttons: u32,
            pub Touches: u32,
            pub NearTouches: u32,
            pub LIndexTrigger: f32,
            pub RIndexTrigger: f32,
            pub LHandTrigger: f32,
            pub RHandTrigger: f32,
            pub LThumbstick: crate::GlobalNamespace::OVRPlugin_Vector2f,
            pub RThumbstick: crate::GlobalNamespace::OVRPlugin_Vector2f,
            pub LTouchpad: crate::GlobalNamespace::OVRPlugin_Vector2f,
            pub RTouchpad: crate::GlobalNamespace::OVRPlugin_Vector2f,
        }
        methods {
            inst fn _ctor(cs: crate::GlobalNamespace::OVRPlugin_ControllerState) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+ControllerState4")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/ControllerState4", feature = "OVRPlugin+ControllerState4")]
    struct OVRPlugin_ControllerState4 {
        fields {
            pub ConnectedControllers: u32,
            pub Buttons: u32,
            pub Touches: u32,
            pub NearTouches: u32,
            pub LIndexTrigger: f32,
            pub RIndexTrigger: f32,
            pub LHandTrigger: f32,
            pub RHandTrigger: f32,
            pub LThumbstick: crate::GlobalNamespace::OVRPlugin_Vector2f,
            pub RThumbstick: crate::GlobalNamespace::OVRPlugin_Vector2f,
            pub LTouchpad: crate::GlobalNamespace::OVRPlugin_Vector2f,
            pub RTouchpad: crate::GlobalNamespace::OVRPlugin_Vector2f,
            pub LBatteryPercentRemaining: u8,
            pub RBatteryPercentRemaining: u8,
            pub LRecenterCount: u8,
            pub RRecenterCount: u8,
            pub Reserved_27: u8,
            pub Reserved_26: u8,
            pub Reserved_25: u8,
            pub Reserved_24: u8,
            pub Reserved_23: u8,
            pub Reserved_22: u8,
            pub Reserved_21: u8,
            pub Reserved_20: u8,
            pub Reserved_19: u8,
            pub Reserved_18: u8,
            pub Reserved_17: u8,
            pub Reserved_16: u8,
            pub Reserved_15: u8,
            pub Reserved_14: u8,
            pub Reserved_13: u8,
            pub Reserved_12: u8,
            pub Reserved_11: u8,
            pub Reserved_10: u8,
            pub Reserved_09: u8,
            pub Reserved_08: u8,
            pub Reserved_07: u8,
            pub Reserved_06: u8,
            pub Reserved_05: u8,
            pub Reserved_04: u8,
            pub Reserved_03: u8,
            pub Reserved_02: u8,
            pub Reserved_01: u8,
            pub Reserved_00: u8,
        }
        methods {
            inst fn _ctor(cs: crate::GlobalNamespace::OVRPlugin_ControllerState2) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+ControllerState5")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/ControllerState5", feature = "OVRPlugin+ControllerState5")]
    struct OVRPlugin_ControllerState5 {
        fields {
            pub ConnectedControllers: u32,
            pub Buttons: u32,
            pub Touches: u32,
            pub NearTouches: u32,
            pub LIndexTrigger: f32,
            pub RIndexTrigger: f32,
            pub LHandTrigger: f32,
            pub RHandTrigger: f32,
            pub LThumbstick: crate::GlobalNamespace::OVRPlugin_Vector2f,
            pub RThumbstick: crate::GlobalNamespace::OVRPlugin_Vector2f,
            pub LTouchpad: crate::GlobalNamespace::OVRPlugin_Vector2f,
            pub RTouchpad: crate::GlobalNamespace::OVRPlugin_Vector2f,
            pub LBatteryPercentRemaining: u8,
            pub RBatteryPercentRemaining: u8,
            pub LRecenterCount: u8,
            pub RRecenterCount: u8,
            pub LThumbRestForce: f32,
            pub RThumbRestForce: f32,
            pub LStylusForce: f32,
            pub RStylusForce: f32,
            pub LIndexTriggerCurl: f32,
            pub RIndexTriggerCurl: f32,
            pub LIndexTriggerSlide: f32,
            pub RIndexTriggerSlide: f32,
        }
        methods {
            inst fn _ctor(cs: crate::GlobalNamespace::OVRPlugin_ControllerState4) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+ControllerState6")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/ControllerState6", feature = "OVRPlugin+ControllerState6")]
    struct OVRPlugin_ControllerState6 {
        fields {
            pub ConnectedControllers: u32,
            pub Buttons: u32,
            pub Touches: u32,
            pub NearTouches: u32,
            pub LIndexTrigger: f32,
            pub RIndexTrigger: f32,
            pub LHandTrigger: f32,
            pub RHandTrigger: f32,
            pub LThumbstick: crate::GlobalNamespace::OVRPlugin_Vector2f,
            pub RThumbstick: crate::GlobalNamespace::OVRPlugin_Vector2f,
            pub LTouchpad: crate::GlobalNamespace::OVRPlugin_Vector2f,
            pub RTouchpad: crate::GlobalNamespace::OVRPlugin_Vector2f,
            pub LBatteryPercentRemaining: u8,
            pub RBatteryPercentRemaining: u8,
            pub LRecenterCount: u8,
            pub RRecenterCount: u8,
            pub LThumbRestForce: f32,
            pub RThumbRestForce: f32,
            pub LStylusForce: f32,
            pub RStylusForce: f32,
            pub LIndexTriggerCurl: f32,
            pub RIndexTriggerCurl: f32,
            pub LIndexTriggerSlide: f32,
            pub RIndexTriggerSlide: f32,
            pub LIndexTriggerForce: f32,
            pub RIndexTriggerForce: f32,
        }
        methods {
            inst fn _ctor(cs: crate::GlobalNamespace::OVRPlugin_ControllerState5) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+DynamicObjectClass")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/DynamicObjectClass")]
    enum OVRPlugin_DynamicObjectClass: i32 {
        None = 0i32,
        Keyboard = 1000587000i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+DynamicObjectData")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/DynamicObjectData", feature = "OVRPlugin+DynamicObjectData")]
    struct OVRPlugin_DynamicObjectData {
        fields {
            pub ClassType: crate::GlobalNamespace::OVRPlugin_DynamicObjectClass,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+DynamicObjectTrackedClassesSetInfo")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/DynamicObjectTrackedClassesSetInfo", feature = "OVRPlugin+DynamicObjectTrackedClassesSetInfo")]
    struct OVRPlugin_DynamicObjectTrackedClassesSetInfo {
        fields {
            pub Classes: __il::Gc<__il::Il2CppObject>,
            pub ClassCount: u32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+EventDataBuffer")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/EventDataBuffer", feature = "OVRPlugin+EventDataBuffer")]
    struct OVRPlugin_EventDataBuffer {
        fields {
            pub EventType: crate::GlobalNamespace::OVRPlugin_EventType,
            pub EventData: __il::Gc<__il::Il2CppArray<u8>>,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+EventType")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/EventType")]
    enum OVRPlugin_EventType: i32 {
        Unknown = 0i32,
        DisplayRefreshRateChanged = 1i32,
        SpatialAnchorCreateComplete = 49i32,
        SpaceSetComponentStatusComplete = 50i32,
        SpaceQueryResults = 51i32,
        SpaceQueryComplete = 52i32,
        SpaceSaveComplete = 53i32,
        SpaceEraseComplete = 54i32,
        SpaceShareResult = 56i32,
        SpaceListSaveResult = 57i32,
        SpaceShareToGroupsComplete = 58i32,
        SceneCaptureComplete = 100i32,
        VirtualKeyboardCommitText = 201i32,
        VirtualKeyboardBackspace = 202i32,
        VirtualKeyboardEnter = 203i32,
        VirtualKeyboardShown = 204i32,
        VirtualKeyboardHidden = 205i32,
        SpaceDiscoveryResultsAvailable = 300i32,
        SpaceDiscoveryComplete = 301i32,
        SpacesSaveResult = 302i32,
        SpacesEraseResult = 303i32,
        ColocationSessionStartAdvertisementComplete = 370i32,
        ColocationSessionAdvertisementComplete = 371i32,
        ColocationSessionStopAdvertisementComplete = 372i32,
        ColocationSessionStartDiscoveryComplete = 373i32,
        ColocationSessionDiscoveryResult = 374i32,
        ColocationSessionDiscoveryComplete = 375i32,
        ColocationSessionStopDiscoveryComplete = 376i32,
        PassthroughLayerResumed = 500i32,
        BoundaryVisibilityChanged = 510i32,
        CreateDynamicObjectTrackerResult = 650i32,
        SetDynamicObjectTrackedClassesResult = 651i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Eye")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Eye")]
    enum OVRPlugin_Eye: i32 {
        Left = 0i32,
        Right = 1i32,
        Count = 2i32,
        None = -1i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+EyeGazeState")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/EyeGazeState", feature = "OVRPlugin+EyeGazeState")]
    struct OVRPlugin_EyeGazeState {
        fields {
            pub Pose: crate::GlobalNamespace::OVRPlugin_Posef,
            pub Confidence: f32,
            pub _isValid: crate::GlobalNamespace::OVRPlugin_Bool,
        }
        methods {
            inst fn get_IsValid() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+EyeGazesState")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/EyeGazesState", feature = "OVRPlugin+EyeGazesState")]
    struct OVRPlugin_EyeGazesState {
        fields {
            pub EyeGazes: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_EyeGazeState>>,
            pub Time: f64,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+EyeGazesStateInternal")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/EyeGazesStateInternal", feature = "OVRPlugin+EyeGazesStateInternal")]
    struct OVRPlugin_EyeGazesStateInternal {
        fields {
            pub EyeGazes_0: crate::GlobalNamespace::OVRPlugin_EyeGazeState,
            pub EyeGazes_1: crate::GlobalNamespace::OVRPlugin_EyeGazeState,
            pub Time: f64,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+EyeTextureFormat")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/EyeTextureFormat")]
    enum OVRPlugin_EyeTextureFormat: i32 {
        Default = 0i32,
        R8G8B8A8 = 1i32,
        R16G16B16A16_FP = 2i32,
        R11G11B10_FP = 3i32,
        B8G8R8A8_sRGB = 4i32,
        B8G8R8A8 = 5i32,
        R5G6B5 = 11i32,
        EnumSize = 2147483647i32,
        ;
        R8G8B8A8_sRGB = Default,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+FaceConstants")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/FaceConstants")]
    enum OVRPlugin_FaceConstants: i32 {
        MaxFaceRegionConfidences = 2i32,
        FaceVisemesCount = 15i32,
        MaxFaceExpressions = 63i32,
        MaxFaceExpressions2 = 70i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+FaceExpression")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/FaceExpression")]
    enum OVRPlugin_FaceExpression: i32 {
        Brow_Lowerer_L = 0i32,
        Brow_Lowerer_R = 1i32,
        Cheek_Puff_L = 2i32,
        Cheek_Puff_R = 3i32,
        Cheek_Raiser_L = 4i32,
        Cheek_Raiser_R = 5i32,
        Cheek_Suck_L = 6i32,
        Cheek_Suck_R = 7i32,
        Chin_Raiser_B = 8i32,
        Chin_Raiser_T = 9i32,
        Dimpler_L = 10i32,
        Dimpler_R = 11i32,
        Eyes_Closed_L = 12i32,
        Eyes_Closed_R = 13i32,
        Eyes_Look_Down_L = 14i32,
        Eyes_Look_Down_R = 15i32,
        Eyes_Look_Left_L = 16i32,
        Eyes_Look_Left_R = 17i32,
        Eyes_Look_Right_L = 18i32,
        Eyes_Look_Right_R = 19i32,
        Eyes_Look_Up_L = 20i32,
        Eyes_Look_Up_R = 21i32,
        Inner_Brow_Raiser_L = 22i32,
        Inner_Brow_Raiser_R = 23i32,
        Jaw_Drop = 24i32,
        Jaw_Sideways_Left = 25i32,
        Jaw_Sideways_Right = 26i32,
        Jaw_Thrust = 27i32,
        Lid_Tightener_L = 28i32,
        Lid_Tightener_R = 29i32,
        Lip_Corner_Depressor_L = 30i32,
        Lip_Corner_Depressor_R = 31i32,
        Lip_Corner_Puller_L = 32i32,
        Lip_Corner_Puller_R = 33i32,
        Lip_Funneler_LB = 34i32,
        Lip_Funneler_LT = 35i32,
        Lip_Funneler_RB = 36i32,
        Lip_Funneler_RT = 37i32,
        Lip_Pressor_L = 38i32,
        Lip_Pressor_R = 39i32,
        Lip_Pucker_L = 40i32,
        Lip_Pucker_R = 41i32,
        Lip_Stretcher_L = 42i32,
        Lip_Stretcher_R = 43i32,
        Lip_Suck_LB = 44i32,
        Lip_Suck_LT = 45i32,
        Lip_Suck_RB = 46i32,
        Lip_Suck_RT = 47i32,
        Lip_Tightener_L = 48i32,
        Lip_Tightener_R = 49i32,
        Lips_Toward = 50i32,
        Lower_Lip_Depressor_L = 51i32,
        Lower_Lip_Depressor_R = 52i32,
        Mouth_Left = 53i32,
        Mouth_Right = 54i32,
        Nose_Wrinkler_L = 55i32,
        Nose_Wrinkler_R = 56i32,
        Outer_Brow_Raiser_L = 57i32,
        Outer_Brow_Raiser_R = 58i32,
        Upper_Lid_Raiser_L = 59i32,
        Upper_Lid_Raiser_R = 60i32,
        Upper_Lip_Raiser_L = 61i32,
        Upper_Lip_Raiser_R = 62i32,
        Max = 63i32,
        Invalid = -1i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+FaceExpression2")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/FaceExpression2")]
    enum OVRPlugin_FaceExpression2: i32 {
        Brow_Lowerer_L = 0i32,
        Brow_Lowerer_R = 1i32,
        Cheek_Puff_L = 2i32,
        Cheek_Puff_R = 3i32,
        Cheek_Raiser_L = 4i32,
        Cheek_Raiser_R = 5i32,
        Cheek_Suck_L = 6i32,
        Cheek_Suck_R = 7i32,
        Chin_Raiser_B = 8i32,
        Chin_Raiser_T = 9i32,
        Dimpler_L = 10i32,
        Dimpler_R = 11i32,
        Eyes_Closed_L = 12i32,
        Eyes_Closed_R = 13i32,
        Eyes_Look_Down_L = 14i32,
        Eyes_Look_Down_R = 15i32,
        Eyes_Look_Left_L = 16i32,
        Eyes_Look_Left_R = 17i32,
        Eyes_Look_Right_L = 18i32,
        Eyes_Look_Right_R = 19i32,
        Eyes_Look_Up_L = 20i32,
        Eyes_Look_Up_R = 21i32,
        Inner_Brow_Raiser_L = 22i32,
        Inner_Brow_Raiser_R = 23i32,
        Jaw_Drop = 24i32,
        Jaw_Sideways_Left = 25i32,
        Jaw_Sideways_Right = 26i32,
        Jaw_Thrust = 27i32,
        Lid_Tightener_L = 28i32,
        Lid_Tightener_R = 29i32,
        Lip_Corner_Depressor_L = 30i32,
        Lip_Corner_Depressor_R = 31i32,
        Lip_Corner_Puller_L = 32i32,
        Lip_Corner_Puller_R = 33i32,
        Lip_Funneler_LB = 34i32,
        Lip_Funneler_LT = 35i32,
        Lip_Funneler_RB = 36i32,
        Lip_Funneler_RT = 37i32,
        Lip_Pressor_L = 38i32,
        Lip_Pressor_R = 39i32,
        Lip_Pucker_L = 40i32,
        Lip_Pucker_R = 41i32,
        Lip_Stretcher_L = 42i32,
        Lip_Stretcher_R = 43i32,
        Lip_Suck_LB = 44i32,
        Lip_Suck_LT = 45i32,
        Lip_Suck_RB = 46i32,
        Lip_Suck_RT = 47i32,
        Lip_Tightener_L = 48i32,
        Lip_Tightener_R = 49i32,
        Lips_Toward = 50i32,
        Lower_Lip_Depressor_L = 51i32,
        Lower_Lip_Depressor_R = 52i32,
        Mouth_Left = 53i32,
        Mouth_Right = 54i32,
        Nose_Wrinkler_L = 55i32,
        Nose_Wrinkler_R = 56i32,
        Outer_Brow_Raiser_L = 57i32,
        Outer_Brow_Raiser_R = 58i32,
        Upper_Lid_Raiser_L = 59i32,
        Upper_Lid_Raiser_R = 60i32,
        Upper_Lip_Raiser_L = 61i32,
        Upper_Lip_Raiser_R = 62i32,
        Tongue_Tip_Interdental = 63i32,
        Tongue_Tip_Alveolar = 64i32,
        Tongue_Front_Dorsal_Palate = 65i32,
        Tongue_Mid_Dorsal_Palate = 66i32,
        Tongue_Back_Dorsal_Velar = 67i32,
        Tongue_Out = 68i32,
        Tongue_Retreat = 69i32,
        Max = 70i32,
        Invalid = -1i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+FaceExpressionStatus")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/FaceExpressionStatus", feature = "OVRPlugin+FaceExpressionStatus")]
    struct OVRPlugin_FaceExpressionStatus {
        fields {
            pub IsValid: bool,
            pub IsEyeFollowingBlendshapesValid: bool,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+FaceExpressionStatusInternal")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/FaceExpressionStatusInternal", feature = "OVRPlugin+FaceExpressionStatusInternal")]
    struct OVRPlugin_FaceExpressionStatusInternal {
        fields {
            pub IsValid: crate::GlobalNamespace::OVRPlugin_Bool,
            pub IsEyeFollowingBlendshapesValid: crate::GlobalNamespace::OVRPlugin_Bool,
        }
        methods {
            inst fn ToFaceExpressionStatus() -> crate::GlobalNamespace::OVRPlugin_FaceExpressionStatus;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+FaceRegionConfidence")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/FaceRegionConfidence")]
    enum OVRPlugin_FaceRegionConfidence: i32 {
        Lower = 0i32,
        Upper = 1i32,
        Max = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+FaceState")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/FaceState", feature = "OVRPlugin+FaceState")]
    struct OVRPlugin_FaceState {
        fields {
            pub ExpressionWeights: __il::Gc<__il::Il2CppArray<f32>>,
            pub ExpressionWeightConfidences: __il::Gc<__il::Il2CppArray<f32>>,
            pub Status: crate::GlobalNamespace::OVRPlugin_FaceExpressionStatus,
            pub DataSource: crate::GlobalNamespace::OVRPlugin_FaceTrackingDataSource,
            pub Time: f64,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+FaceState2Internal")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/FaceState2Internal", feature = "OVRPlugin+FaceState2Internal")]
    struct OVRPlugin_FaceState2Internal {
        fields {
            pub ExpressionWeights_0: f32,
            pub ExpressionWeights_1: f32,
            pub ExpressionWeights_2: f32,
            pub ExpressionWeights_3: f32,
            pub ExpressionWeights_4: f32,
            pub ExpressionWeights_5: f32,
            pub ExpressionWeights_6: f32,
            pub ExpressionWeights_7: f32,
            pub ExpressionWeights_8: f32,
            pub ExpressionWeights_9: f32,
            pub ExpressionWeights_10: f32,
            pub ExpressionWeights_11: f32,
            pub ExpressionWeights_12: f32,
            pub ExpressionWeights_13: f32,
            pub ExpressionWeights_14: f32,
            pub ExpressionWeights_15: f32,
            pub ExpressionWeights_16: f32,
            pub ExpressionWeights_17: f32,
            pub ExpressionWeights_18: f32,
            pub ExpressionWeights_19: f32,
            pub ExpressionWeights_20: f32,
            pub ExpressionWeights_21: f32,
            pub ExpressionWeights_22: f32,
            pub ExpressionWeights_23: f32,
            pub ExpressionWeights_24: f32,
            pub ExpressionWeights_25: f32,
            pub ExpressionWeights_26: f32,
            pub ExpressionWeights_27: f32,
            pub ExpressionWeights_28: f32,
            pub ExpressionWeights_29: f32,
            pub ExpressionWeights_30: f32,
            pub ExpressionWeights_31: f32,
            pub ExpressionWeights_32: f32,
            pub ExpressionWeights_33: f32,
            pub ExpressionWeights_34: f32,
            pub ExpressionWeights_35: f32,
            pub ExpressionWeights_36: f32,
            pub ExpressionWeights_37: f32,
            pub ExpressionWeights_38: f32,
            pub ExpressionWeights_39: f32,
            pub ExpressionWeights_40: f32,
            pub ExpressionWeights_41: f32,
            pub ExpressionWeights_42: f32,
            pub ExpressionWeights_43: f32,
            pub ExpressionWeights_44: f32,
            pub ExpressionWeights_45: f32,
            pub ExpressionWeights_46: f32,
            pub ExpressionWeights_47: f32,
            pub ExpressionWeights_48: f32,
            pub ExpressionWeights_49: f32,
            pub ExpressionWeights_50: f32,
            pub ExpressionWeights_51: f32,
            pub ExpressionWeights_52: f32,
            pub ExpressionWeights_53: f32,
            pub ExpressionWeights_54: f32,
            pub ExpressionWeights_55: f32,
            pub ExpressionWeights_56: f32,
            pub ExpressionWeights_57: f32,
            pub ExpressionWeights_58: f32,
            pub ExpressionWeights_59: f32,
            pub ExpressionWeights_60: f32,
            pub ExpressionWeights_61: f32,
            pub ExpressionWeights_62: f32,
            pub ExpressionWeights_63: f32,
            pub ExpressionWeights_64: f32,
            pub ExpressionWeights_65: f32,
            pub ExpressionWeights_66: f32,
            pub ExpressionWeights_67: f32,
            pub ExpressionWeights_68: f32,
            pub ExpressionWeights_69: f32,
            pub ExpressionWeightConfidences_0: f32,
            pub ExpressionWeightConfidences_1: f32,
            pub Status: crate::GlobalNamespace::OVRPlugin_FaceExpressionStatusInternal,
            pub DataSource: crate::GlobalNamespace::OVRPlugin_FaceTrackingDataSource,
            pub Time: f64,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+FaceStateInternal")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/FaceStateInternal", feature = "OVRPlugin+FaceStateInternal")]
    struct OVRPlugin_FaceStateInternal {
        fields {
            pub ExpressionWeights_0: f32,
            pub ExpressionWeights_1: f32,
            pub ExpressionWeights_2: f32,
            pub ExpressionWeights_3: f32,
            pub ExpressionWeights_4: f32,
            pub ExpressionWeights_5: f32,
            pub ExpressionWeights_6: f32,
            pub ExpressionWeights_7: f32,
            pub ExpressionWeights_8: f32,
            pub ExpressionWeights_9: f32,
            pub ExpressionWeights_10: f32,
            pub ExpressionWeights_11: f32,
            pub ExpressionWeights_12: f32,
            pub ExpressionWeights_13: f32,
            pub ExpressionWeights_14: f32,
            pub ExpressionWeights_15: f32,
            pub ExpressionWeights_16: f32,
            pub ExpressionWeights_17: f32,
            pub ExpressionWeights_18: f32,
            pub ExpressionWeights_19: f32,
            pub ExpressionWeights_20: f32,
            pub ExpressionWeights_21: f32,
            pub ExpressionWeights_22: f32,
            pub ExpressionWeights_23: f32,
            pub ExpressionWeights_24: f32,
            pub ExpressionWeights_25: f32,
            pub ExpressionWeights_26: f32,
            pub ExpressionWeights_27: f32,
            pub ExpressionWeights_28: f32,
            pub ExpressionWeights_29: f32,
            pub ExpressionWeights_30: f32,
            pub ExpressionWeights_31: f32,
            pub ExpressionWeights_32: f32,
            pub ExpressionWeights_33: f32,
            pub ExpressionWeights_34: f32,
            pub ExpressionWeights_35: f32,
            pub ExpressionWeights_36: f32,
            pub ExpressionWeights_37: f32,
            pub ExpressionWeights_38: f32,
            pub ExpressionWeights_39: f32,
            pub ExpressionWeights_40: f32,
            pub ExpressionWeights_41: f32,
            pub ExpressionWeights_42: f32,
            pub ExpressionWeights_43: f32,
            pub ExpressionWeights_44: f32,
            pub ExpressionWeights_45: f32,
            pub ExpressionWeights_46: f32,
            pub ExpressionWeights_47: f32,
            pub ExpressionWeights_48: f32,
            pub ExpressionWeights_49: f32,
            pub ExpressionWeights_50: f32,
            pub ExpressionWeights_51: f32,
            pub ExpressionWeights_52: f32,
            pub ExpressionWeights_53: f32,
            pub ExpressionWeights_54: f32,
            pub ExpressionWeights_55: f32,
            pub ExpressionWeights_56: f32,
            pub ExpressionWeights_57: f32,
            pub ExpressionWeights_58: f32,
            pub ExpressionWeights_59: f32,
            pub ExpressionWeights_60: f32,
            pub ExpressionWeights_61: f32,
            pub ExpressionWeights_62: f32,
            pub ExpressionWeightConfidences_0: f32,
            pub ExpressionWeightConfidences_1: f32,
            pub Status: crate::GlobalNamespace::OVRPlugin_FaceExpressionStatusInternal,
            pub Time: f64,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+FaceTrackingDataSource")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/FaceTrackingDataSource")]
    enum OVRPlugin_FaceTrackingDataSource: i32 {
        Visual = 0i32,
        Audio = 1i32,
        Count = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+FaceViseme")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/FaceViseme")]
    enum OVRPlugin_FaceViseme: i32 {
        SIL = 0i32,
        PP = 1i32,
        FF = 2i32,
        TH = 3i32,
        DD = 4i32,
        KK = 5i32,
        CH = 6i32,
        SS = 7i32,
        NN = 8i32,
        RR = 9i32,
        AA = 10i32,
        E = 11i32,
        IH = 12i32,
        OH = 13i32,
        OU = 14i32,
        Count = 15i32,
        Invalid = -1i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+FaceVisemesState")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/FaceVisemesState", feature = "OVRPlugin+FaceVisemesState")]
    struct OVRPlugin_FaceVisemesState {
        fields {
            pub IsValid: bool,
            pub Visemes: __il::Gc<__il::Il2CppArray<f32>>,
            pub Time: f64,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+FaceVisemesStateInternal")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/FaceVisemesStateInternal", feature = "OVRPlugin+FaceVisemesStateInternal")]
    struct OVRPlugin_FaceVisemesStateInternal {
        fields {
            pub IsValid: crate::GlobalNamespace::OVRPlugin_Bool,
            pub Visemes_0: f32,
            pub Visemes_1: f32,
            pub Visemes_2: f32,
            pub Visemes_3: f32,
            pub Visemes_4: f32,
            pub Visemes_5: f32,
            pub Visemes_6: f32,
            pub Visemes_7: f32,
            pub Visemes_8: f32,
            pub Visemes_9: f32,
            pub Visemes_10: f32,
            pub Visemes_11: f32,
            pub Visemes_12: f32,
            pub Visemes_13: f32,
            pub Visemes_14: f32,
            pub Time: f64,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+FeatureType")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/FeatureType")]
    enum OVRPlugin_FeatureType: i32 {
        HandTracking = 0i32,
        KeyboardTracking = 1i32,
        EyeTracking = 2i32,
        FaceTracking = 3i32,
        BodyTracking = 4i32,
        Passthrough = 5i32,
        GazeBasedFoveatedRendering = 6i32,
        Count = 7i32,
        EnumSize = 2147483647i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+FixedFoveatedRenderingLevel")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/FixedFoveatedRenderingLevel")]
    enum OVRPlugin_FixedFoveatedRenderingLevel: i32 {
        Off = 0i32,
        Low = 1i32,
        Medium = 2i32,
        High = 3i32,
        HighTop = 4i32,
        EnumSize = 2147483647i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+FoveatedRenderingLevel")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/FoveatedRenderingLevel")]
    enum OVRPlugin_FoveatedRenderingLevel: i32 {
        Off = 0i32,
        Low = 1i32,
        Medium = 2i32,
        High = 3i32,
        HighTop = 4i32,
        EnumSize = 2147483647i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Fovf")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Fovf", feature = "OVRPlugin+Fovf")]
    struct OVRPlugin_Fovf {
        fields {
            pub UpTan: f32,
            pub DownTan: f32,
            pub LeftTan: f32,
            pub RightTan: f32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+FovfPair")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/FovfPair", feature = "OVRPlugin+FovfPair")]
    struct OVRPlugin_FovfPair {
        fields {
            pub Fov0: crate::GlobalNamespace::OVRPlugin_Fovf,
            pub Fov1: crate::GlobalNamespace::OVRPlugin_Fovf,
        }
        methods {
            inst fn get_Item(i: i32) -> crate::GlobalNamespace::OVRPlugin_Fovf;
            inst fn set_Item(i: i32, value: crate::GlobalNamespace::OVRPlugin_Fovf);
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Frustumf")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Frustumf", feature = "OVRPlugin+Frustumf")]
    struct OVRPlugin_Frustumf {
        fields {
            pub zNear: f32,
            pub zFar: f32,
            pub fovX: f32,
            pub fovY: f32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Frustumf2")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Frustumf2", feature = "OVRPlugin+Frustumf2")]
    struct OVRPlugin_Frustumf2 {
        fields {
            pub zNear: f32,
            pub zFar: f32,
            pub Fov: crate::GlobalNamespace::OVRPlugin_Fovf,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+FutureState")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/FutureState")]
    enum OVRPlugin_FutureState: i32 {
        Pending = 1i32,
        Ready = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+GUID")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/GUID", feature = "OVRPlugin+GUID")]
    class OVRPlugin_GUID: __il::Il2CppObject {
        fields {
            pub a: i32,
            pub b: i16,
            pub c: i16,
            pub d0: u8,
            pub d1: u8,
            pub d2: u8,
            pub d3: u8,
            pub d4: u8,
            pub d5: u8,
            pub d6: u8,
            pub d7: u8,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+GetBoneSkeleton2Delegate")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/GetBoneSkeleton2Delegate", feature = "OVRPlugin+GetBoneSkeleton2Delegate")]
    class OVRPlugin_GetBoneSkeleton2Delegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::GlobalNamespace::OVRPlugin_Bone;
            virtual(13) fn Invoke() -> crate::GlobalNamespace::OVRPlugin_Bone;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+GetBoneSkeleton3Delegate")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/GetBoneSkeleton3Delegate", feature = "OVRPlugin+GetBoneSkeleton3Delegate")]
    class OVRPlugin_GetBoneSkeleton3Delegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::GlobalNamespace::OVRPlugin_Bone;
            virtual(13) fn Invoke() -> crate::GlobalNamespace::OVRPlugin_Bone;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Hand")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Hand")]
    enum OVRPlugin_Hand: i32 {
        HandLeft = 0i32,
        HandRight = 1i32,
        None = -1i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+HandFinger")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/HandFinger")]
    enum OVRPlugin_HandFinger: i32 {
        Thumb = 0i32,
        Index = 1i32,
        Middle = 2i32,
        Ring = 3i32,
        Pinky = 4i32,
        Max = 5i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+HandFingerPinch")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/HandFingerPinch")]
    enum OVRPlugin_HandFingerPinch: i32 {
        Thumb = 1i32,
        Index = 2i32,
        Middle = 4i32,
        Ring = 8i32,
        Pinky = 16i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+HandState")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/HandState", feature = "OVRPlugin+HandState")]
    struct OVRPlugin_HandState {
        fields {
            pub Status: crate::GlobalNamespace::OVRPlugin_HandStatus,
            pub RootPose: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BoneRotations: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_Quatf>>,
            pub BonePositions: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_Vector3f>>,
            pub Pinches: crate::GlobalNamespace::OVRPlugin_HandFingerPinch,
            pub PinchStrength: __il::Gc<__il::Il2CppArray<f32>>,
            pub PointerPose: crate::GlobalNamespace::OVRPlugin_Posef,
            pub HandScale: f32,
            pub HandConfidence: crate::GlobalNamespace::OVRPlugin_TrackingConfidence,
            pub FingerConfidences: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_TrackingConfidence>>,
            pub RequestedTimeStamp: f64,
            pub SampleTimeStamp: f64,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+HandState3Internal")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/HandState3Internal", feature = "OVRPlugin+HandState3Internal")]
    struct OVRPlugin_HandState3Internal {
        fields {
            pub Status: crate::GlobalNamespace::OVRPlugin_HandStatus,
            pub RootPose: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_0: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_1: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_2: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_3: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_4: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_5: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_6: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_7: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_8: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_9: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_10: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_11: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_12: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_13: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_14: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_15: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_16: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_17: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_18: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_19: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_20: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_21: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_22: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_23: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_24: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BonePoses_25: crate::GlobalNamespace::OVRPlugin_Posef,
            pub Pinches: crate::GlobalNamespace::OVRPlugin_HandFingerPinch,
            pub PinchStrength_0: f32,
            pub PinchStrength_1: f32,
            pub PinchStrength_2: f32,
            pub PinchStrength_3: f32,
            pub PinchStrength_4: f32,
            pub PointerPose: crate::GlobalNamespace::OVRPlugin_Posef,
            pub HandScale: f32,
            pub HandConfidence: crate::GlobalNamespace::OVRPlugin_TrackingConfidence,
            pub FingerConfidences_0: crate::GlobalNamespace::OVRPlugin_TrackingConfidence,
            pub FingerConfidences_1: crate::GlobalNamespace::OVRPlugin_TrackingConfidence,
            pub FingerConfidences_2: crate::GlobalNamespace::OVRPlugin_TrackingConfidence,
            pub FingerConfidences_3: crate::GlobalNamespace::OVRPlugin_TrackingConfidence,
            pub FingerConfidences_4: crate::GlobalNamespace::OVRPlugin_TrackingConfidence,
            pub RequestedTimeStamp: f64,
            pub SampleTimeStamp: f64,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+HandStateInternal")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/HandStateInternal", feature = "OVRPlugin+HandStateInternal")]
    struct OVRPlugin_HandStateInternal {
        fields {
            pub Status: crate::GlobalNamespace::OVRPlugin_HandStatus,
            pub RootPose: crate::GlobalNamespace::OVRPlugin_Posef,
            pub BoneRotations_0: crate::GlobalNamespace::OVRPlugin_Quatf,
            pub BoneRotations_1: crate::GlobalNamespace::OVRPlugin_Quatf,
            pub BoneRotations_2: crate::GlobalNamespace::OVRPlugin_Quatf,
            pub BoneRotations_3: crate::GlobalNamespace::OVRPlugin_Quatf,
            pub BoneRotations_4: crate::GlobalNamespace::OVRPlugin_Quatf,
            pub BoneRotations_5: crate::GlobalNamespace::OVRPlugin_Quatf,
            pub BoneRotations_6: crate::GlobalNamespace::OVRPlugin_Quatf,
            pub BoneRotations_7: crate::GlobalNamespace::OVRPlugin_Quatf,
            pub BoneRotations_8: crate::GlobalNamespace::OVRPlugin_Quatf,
            pub BoneRotations_9: crate::GlobalNamespace::OVRPlugin_Quatf,
            pub BoneRotations_10: crate::GlobalNamespace::OVRPlugin_Quatf,
            pub BoneRotations_11: crate::GlobalNamespace::OVRPlugin_Quatf,
            pub BoneRotations_12: crate::GlobalNamespace::OVRPlugin_Quatf,
            pub BoneRotations_13: crate::GlobalNamespace::OVRPlugin_Quatf,
            pub BoneRotations_14: crate::GlobalNamespace::OVRPlugin_Quatf,
            pub BoneRotations_15: crate::GlobalNamespace::OVRPlugin_Quatf,
            pub BoneRotations_16: crate::GlobalNamespace::OVRPlugin_Quatf,
            pub BoneRotations_17: crate::GlobalNamespace::OVRPlugin_Quatf,
            pub BoneRotations_18: crate::GlobalNamespace::OVRPlugin_Quatf,
            pub BoneRotations_19: crate::GlobalNamespace::OVRPlugin_Quatf,
            pub BoneRotations_20: crate::GlobalNamespace::OVRPlugin_Quatf,
            pub BoneRotations_21: crate::GlobalNamespace::OVRPlugin_Quatf,
            pub BoneRotations_22: crate::GlobalNamespace::OVRPlugin_Quatf,
            pub BoneRotations_23: crate::GlobalNamespace::OVRPlugin_Quatf,
            pub Pinches: crate::GlobalNamespace::OVRPlugin_HandFingerPinch,
            pub PinchStrength_0: f32,
            pub PinchStrength_1: f32,
            pub PinchStrength_2: f32,
            pub PinchStrength_3: f32,
            pub PinchStrength_4: f32,
            pub PointerPose: crate::GlobalNamespace::OVRPlugin_Posef,
            pub HandScale: f32,
            pub HandConfidence: crate::GlobalNamespace::OVRPlugin_TrackingConfidence,
            pub FingerConfidences_0: crate::GlobalNamespace::OVRPlugin_TrackingConfidence,
            pub FingerConfidences_1: crate::GlobalNamespace::OVRPlugin_TrackingConfidence,
            pub FingerConfidences_2: crate::GlobalNamespace::OVRPlugin_TrackingConfidence,
            pub FingerConfidences_3: crate::GlobalNamespace::OVRPlugin_TrackingConfidence,
            pub FingerConfidences_4: crate::GlobalNamespace::OVRPlugin_TrackingConfidence,
            pub RequestedTimeStamp: f64,
            pub SampleTimeStamp: f64,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+HandStatus")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/HandStatus")]
    enum OVRPlugin_HandStatus: i32 {
        HandTracked = 1i32,
        InputStateValid = 2i32,
        SystemGestureInProgress = 64i32,
        DominantHand = 128i32,
        MenuPressed = 256i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+HandTrackingState")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/HandTrackingState", feature = "OVRPlugin+HandTrackingState")]
    struct OVRPlugin_HandTrackingState {
        fields {
            pub Microgesture: crate::GlobalNamespace::OVRPlugin_MicrogestureType,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+HandTrackingStateInternal")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/HandTrackingStateInternal", feature = "OVRPlugin+HandTrackingStateInternal")]
    struct OVRPlugin_HandTrackingStateInternal {
        fields {
            pub Microgesture: crate::GlobalNamespace::OVRPlugin_MicrogestureType,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Handedness")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Handedness")]
    enum OVRPlugin_Handedness: i32 {
        Unsupported = 0i32,
        LeftHanded = 1i32,
        RightHanded = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+HapticsAmplitudeEnvelopeVibration")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/HapticsAmplitudeEnvelopeVibration", feature = "OVRPlugin+HapticsAmplitudeEnvelopeVibration")]
    struct OVRPlugin_HapticsAmplitudeEnvelopeVibration {
        fields {
            pub Duration: f32,
            pub AmplitudeCount: u32,
            pub Amplitudes: crate::System::IntPtr,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+HapticsBuffer")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/HapticsBuffer", feature = "OVRPlugin+HapticsBuffer")]
    struct OVRPlugin_HapticsBuffer {
        fields {
            pub Samples: crate::System::IntPtr,
            pub SamplesCount: i32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+HapticsConstants")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/HapticsConstants")]
    enum OVRPlugin_HapticsConstants: i32 {
        MaxSamples = 4000i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+HapticsDesc")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/HapticsDesc", feature = "OVRPlugin+HapticsDesc")]
    struct OVRPlugin_HapticsDesc {
        fields {
            pub SampleRateHz: i32,
            pub SampleSizeInBytes: i32,
            pub MinimumSafeSamplesQueued: i32,
            pub MinimumBufferSamplesCount: i32,
            pub OptimalBufferSamplesCount: i32,
            pub MaximumBufferSamplesCount: i32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+HapticsLocation")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/HapticsLocation")]
    enum OVRPlugin_HapticsLocation: i32 {
        None = 0i32,
        Hand = 1i32,
        Thumb = 2i32,
        Index = 4i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+HapticsPcmVibration")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/HapticsPcmVibration", feature = "OVRPlugin+HapticsPcmVibration")]
    struct OVRPlugin_HapticsPcmVibration {
        fields {
            pub BufferSize: u32,
            pub Buffer: crate::System::IntPtr,
            pub SampleRateHz: f32,
            pub Append: crate::GlobalNamespace::OVRPlugin_Bool,
            pub SamplesConsumed: crate::System::IntPtr,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+HapticsState")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/HapticsState", feature = "OVRPlugin+HapticsState")]
    struct OVRPlugin_HapticsState {
        fields {
            pub SamplesAvailable: i32,
            pub SamplesQueued: i32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+InsightPassthroughColorMapType")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/InsightPassthroughColorMapType")]
    enum OVRPlugin_InsightPassthroughColorMapType: i32 {
        None = 0i32,
        MonoToRgba = 1i32,
        MonoToMono = 2i32,
        BrightnessContrastSaturation = 4i32,
        ColorLut = 6i32,
        InterpolatedColorLut = 7i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+InsightPassthroughKeyboardHandsIntensity")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/InsightPassthroughKeyboardHandsIntensity", feature = "OVRPlugin+InsightPassthroughKeyboardHandsIntensity")]
    struct OVRPlugin_InsightPassthroughKeyboardHandsIntensity {
        fields {
            pub LeftHandIntensity: f32,
            pub RightHandIntensity: f32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+InsightPassthroughStyle")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/InsightPassthroughStyle", feature = "OVRPlugin+InsightPassthroughStyle")]
    struct OVRPlugin_InsightPassthroughStyle {
        fields {
            pub Flags: crate::GlobalNamespace::OVRPlugin_InsightPassthroughStyleFlags,
            pub TextureOpacityFactor: f32,
            pub EdgeColor: crate::GlobalNamespace::OVRPlugin_Colorf,
            pub TextureColorMapType: crate::GlobalNamespace::OVRPlugin_InsightPassthroughColorMapType,
            pub TextureColorMapDataSize: u32,
            pub TextureColorMapData: crate::System::IntPtr,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+InsightPassthroughStyle2")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/InsightPassthroughStyle2", feature = "OVRPlugin+InsightPassthroughStyle2")]
    struct OVRPlugin_InsightPassthroughStyle2 {
        fields {
            pub Flags: crate::GlobalNamespace::OVRPlugin_InsightPassthroughStyleFlags,
            pub TextureOpacityFactor: f32,
            pub EdgeColor: crate::GlobalNamespace::OVRPlugin_Colorf,
            pub TextureColorMapType: crate::GlobalNamespace::OVRPlugin_InsightPassthroughColorMapType,
            pub TextureColorMapDataSize: u32,
            pub TextureColorMapData: crate::System::IntPtr,
            pub LutSource: u64,
            pub LutTarget: u64,
            pub LutWeight: f32,
        }
        methods {
            inst fn CopyTo(target: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_InsightPassthroughStyle>);
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+InsightPassthroughStyleFlags")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/InsightPassthroughStyleFlags")]
    enum OVRPlugin_InsightPassthroughStyleFlags: i32 {
        HasTextureOpacityFactor = 1i32,
        HasEdgeColor = 2i32,
        HasTextureColorMap = 4i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+InteractionProfile")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/InteractionProfile")]
    enum OVRPlugin_InteractionProfile: i32 {
        None = 0i32,
        Touch = 1i32,
        TouchPro = 2i32,
        TouchPlus = 4i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+KeyboardDescription")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/KeyboardDescription", feature = "OVRPlugin+KeyboardDescription")]
    struct OVRPlugin_KeyboardDescription {
        fields {
            pub Name: __il::Gc<__il::Il2CppArray<u8>>,
            pub TrackedKeyboardId: u64,
            pub Dimensions: crate::GlobalNamespace::OVRPlugin_Vector3f,
            pub KeyboardFlags: crate::GlobalNamespace::OVRPlugin_TrackedKeyboardFlags,
            pub SupportedPresentationStyles: crate::GlobalNamespace::OVRPlugin_TrackedKeyboardPresentationStyles,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+KeyboardDescriptionConstants")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/KeyboardDescriptionConstants")]
    enum OVRPlugin_KeyboardDescriptionConstants: i32 {
        NameMaxLength = 128i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+KeyboardState")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/KeyboardState", feature = "OVRPlugin+KeyboardState")]
    struct OVRPlugin_KeyboardState {
        fields {
            pub IsActive: crate::GlobalNamespace::OVRPlugin_Bool,
            pub OrientationValid: crate::GlobalNamespace::OVRPlugin_Bool,
            pub PositionValid: crate::GlobalNamespace::OVRPlugin_Bool,
            pub OrientationTracked: crate::GlobalNamespace::OVRPlugin_Bool,
            pub PositionTracked: crate::GlobalNamespace::OVRPlugin_Bool,
            pub PoseState: crate::GlobalNamespace::OVRPlugin_PoseStatef,
            pub ContrastParameters: crate::GlobalNamespace::OVRPlugin_Vector4f,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Ktx")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Ktx", feature = "OVRPlugin+Ktx")]
    class OVRPlugin_Ktx: __il::Il2CppObject {
        methods {
            static fn DestroyKtxTexture(texture: crate::System::IntPtr) -> bool;
            static fn GetKtxTextureData(texture: crate::System::IntPtr, textureData: crate::System::IntPtr, bufferSize: u32) -> bool;
            static fn GetKtxTextureHeight(texture: crate::System::IntPtr) -> u32;
            static fn GetKtxTextureSize(texture: crate::System::IntPtr) -> u32;
            static fn GetKtxTextureWidth(texture: crate::System::IntPtr) -> u32;
            static fn LoadKtxFromMemory(dataPtr: crate::System::IntPtr, length: u32) -> crate::System::IntPtr;
            ctor fn New();
            static fn TranscodeKtxTexture(texture: crate::System::IntPtr, format: u32) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+LayerDesc")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/LayerDesc", feature = "OVRPlugin+LayerDesc")]
    struct OVRPlugin_LayerDesc {
        fields {
            pub Shape: crate::GlobalNamespace::OVRPlugin_OverlayShape,
            pub Layout: crate::GlobalNamespace::OVRPlugin_LayerLayout,
            pub TextureSize: crate::GlobalNamespace::OVRPlugin_Sizei,
            pub MipLevels: i32,
            pub SampleCount: i32,
            pub Format: crate::GlobalNamespace::OVRPlugin_EyeTextureFormat,
            pub LayerFlags: i32,
            pub Fov: crate::GlobalNamespace::OVRPlugin_FovfPair,
            pub VisibleRect: crate::GlobalNamespace::OVRPlugin_RectfPair,
            pub MaxViewportSize: crate::GlobalNamespace::OVRPlugin_Sizei,
            pub DepthFormat: crate::GlobalNamespace::OVRPlugin_EyeTextureFormat,
            pub MotionVectorFormat: crate::GlobalNamespace::OVRPlugin_EyeTextureFormat,
            pub MotionVectorDepthFormat: crate::GlobalNamespace::OVRPlugin_EyeTextureFormat,
            pub MotionVectorTextureSize: crate::GlobalNamespace::OVRPlugin_Sizei,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+LayerFlags")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/LayerFlags")]
    enum OVRPlugin_LayerFlags: i32 {
        Static = 1i32,
        LoadingScreen = 2i32,
        SymmetricFov = 4i32,
        TextureOriginAtBottomLeft = 8i32,
        ChromaticAberrationCorrection = 16i32,
        NoAllocation = 32i32,
        ProtectedContent = 64i32,
        AndroidSurfaceSwapChain = 128i32,
        BicubicFiltering = 16384i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+LayerLayout")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/LayerLayout")]
    enum OVRPlugin_LayerLayout: i32 {
        Stereo = 0i32,
        Mono = 1i32,
        DoubleWide = 2i32,
        Array = 3i32,
        EnumSize = 15i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+LayerSharpenType")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/LayerSharpenType")]
    enum OVRPlugin_LayerSharpenType: i32 {
        None = 0i32,
        Normal = 8192i32,
        Quality = 65536i32,
        Automatic = 262144i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+LayerSubmit")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/LayerSubmit", feature = "OVRPlugin+LayerSubmit")]
    struct OVRPlugin_LayerSubmit {
        fields {
            pub LayerId: i32,
            pub TextureStage: i32,
            pub ViewportRect: crate::GlobalNamespace::OVRPlugin_RectiPair,
            pub Pose: crate::GlobalNamespace::OVRPlugin_Posef,
            pub LayerSubmitFlags: i32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+LayerSuperSamplingType")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/LayerSuperSamplingType")]
    enum OVRPlugin_LayerSuperSamplingType: i32 {
        None = 0i32,
        Quality = 256i32,
        Normal = 4096i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+LogCallback2DelegateType")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/LogCallback2DelegateType", feature = "OVRPlugin+LogCallback2DelegateType")]
    class OVRPlugin_LogCallback2DelegateType: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(logLevel: crate::GlobalNamespace::OVRPlugin_LogLevel, message: crate::System::IntPtr, _cordl_size: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(logLevel: crate::GlobalNamespace::OVRPlugin_LogLevel, message: crate::System::IntPtr, _cordl_size: i32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+LogLevel")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/LogLevel")]
    enum OVRPlugin_LogLevel: i32 {
        Debug = 0i32,
        Info = 1i32,
        Error = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Media")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Media", feature = "OVRPlugin+Media")]
    class OVRPlugin_Media: __il::Il2CppObject {
        types {
            #[cfg(feature = "OVRPlugin+Media+InputVideoBufferType")]
            pub InputVideoBufferType = crate::GlobalNamespace::OVRPlugin_Media_InputVideoBufferType;
            #[cfg(feature = "OVRPlugin+Media+MrcActivationMode")]
            pub MrcActivationMode = crate::GlobalNamespace::OVRPlugin_Media_MrcActivationMode;
            #[cfg(feature = "OVRPlugin+Media+PlatformCameraMode")]
            pub PlatformCameraMode = crate::GlobalNamespace::OVRPlugin_Media_PlatformCameraMode;
        }
        methods {
            static fn EncodeMrcFrame_IntPtr_IntPtr_Il2CppArray_i32_f64_ByRefMut0(textureHandle: crate::System::IntPtr, fgTextureHandle: crate::System::IntPtr, audioData: __il::Gc<__il::Il2CppArray<f32>>, audioFrames: i32, audioChannels: i32, timestamp: f64, poseTime: f64, outSyncId: __il::ByRefMut<i32>) -> bool = "EncodeMrcFrame";
            static fn EncodeMrcFrame_RenderTexture_Il2CppArray_i32_f64_ByRefMut1(frame: __il::Gc<crate::UnityEngine::RenderTexture>, audioData: __il::Gc<__il::Il2CppArray<f32>>, audioFrames: i32, audioChannels: i32, timestamp: f64, poseTime: f64, outSyncId: __il::ByRefMut<i32>) -> bool = "EncodeMrcFrame";
            static fn GetInitialized() -> bool;
            static fn GetMrcActivationMode() -> crate::GlobalNamespace::OVRPlugin_Media_MrcActivationMode;
            static fn GetMrcAudioSampleRate() -> i32;
            static fn GetMrcFrameImageFlipped() -> bool;
            static fn GetMrcFrameSize(frameWidth: __il::ByRefMut<i32>, frameHeight: __il::ByRefMut<i32>);
            static fn GetMrcInputVideoBufferType() -> crate::GlobalNamespace::OVRPlugin_Media_InputVideoBufferType;
            static fn GetPlatformCameraMode() -> crate::GlobalNamespace::OVRPlugin_Media_PlatformCameraMode;
            static fn Initialize() -> bool;
            static fn IsCastingToRemoteClient() -> bool;
            static fn IsMrcActivated() -> bool;
            static fn IsMrcEnabled() -> bool;
            ctor fn New();
            static fn SetAvailableQueueIndexVulkan(queueIndexVk: u32) -> bool;
            static fn SetMrcActivationMode(mode: crate::GlobalNamespace::OVRPlugin_Media_MrcActivationMode) -> bool;
            static fn SetMrcAudioSampleRate(sampleRate: i32) -> bool;
            static fn SetMrcFrameImageFlipped(imageFlipped: bool) -> bool;
            static fn SetMrcFrameSize(frameWidth: i32, frameHeight: i32) -> bool;
            static fn SetMrcHeadsetControllerPose(headsetPose: crate::GlobalNamespace::OVRPlugin_Posef, leftControllerPose: crate::GlobalNamespace::OVRPlugin_Posef, rightControllerPose: crate::GlobalNamespace::OVRPlugin_Posef) -> bool;
            static fn SetMrcInputVideoBufferType(videoBufferType: crate::GlobalNamespace::OVRPlugin_Media_InputVideoBufferType) -> bool;
            static fn SetPlatformCameraMode(mode: crate::GlobalNamespace::OVRPlugin_Media_PlatformCameraMode) -> bool;
            static fn SetPlatformInitialized() -> bool;
            static fn Shutdown() -> bool;
            static fn SyncMrcFrame(syncId: i32) -> bool;
            static fn Update() -> bool;
            static fn UseMrcDebugCamera() -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Media+InputVideoBufferType")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Media/InputVideoBufferType")]
    enum OVRPlugin_Media_InputVideoBufferType: i32 {
        Memory = 0i32,
        TextureHandle = 1i32,
        EnumSize = 2147483647i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Media+MrcActivationMode")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Media/MrcActivationMode")]
    enum OVRPlugin_Media_MrcActivationMode: i32 {
        Automatic = 0i32,
        Disabled = 1i32,
        EnumSize = 2147483647i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Media+PlatformCameraMode")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Media/PlatformCameraMode")]
    enum OVRPlugin_Media_PlatformCameraMode: i32 {
        Initialized = 0i32,
        UserControlled = 1i32,
        SmartNavigated = 2i32,
        StabilizedPoV = 3i32,
        RemoteDroneControlled = 4i32,
        RemoteSpatialMapped = 5i32,
        SpectatorMode = 6i32,
        MobileMRC = 7i32,
        EnumSize = 2147483647i32,
        Disabled = -1i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Mesh")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Mesh", feature = "OVRPlugin+Mesh")]
    class OVRPlugin_Mesh: __il::Il2CppObject {
        fields {
            pub Type: crate::GlobalNamespace::OVRPlugin_MeshType,
            pub NumVertices: u32,
            pub NumIndices: u32,
            pub VertexPositions: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_Vector3f>>,
            pub Indices: __il::Gc<__il::Il2CppArray<i16>>,
            pub VertexNormals: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_Vector3f>>,
            pub VertexUV0: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_Vector2f>>,
            pub BlendIndices: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_Vector4s>>,
            pub BlendWeights: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_Vector4f>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+MeshConstants")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/MeshConstants")]
    enum OVRPlugin_MeshConstants: i32 {
        MaxVertices = 3000i32,
        MaxIndices = 18000i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+MeshType")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/MeshType")]
    enum OVRPlugin_MeshType: i32 {
        HandLeft = 0i32,
        HandRight = 1i32,
        XRHandLeft = 4i32,
        XRHandRight = 5i32,
        None = -1i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+MicrogestureType")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/MicrogestureType")]
    enum OVRPlugin_MicrogestureType: i32 {
        NoGesture = 0i32,
        SwipeLeft = 1i32,
        SwipeRight = 2i32,
        SwipeForward = 3i32,
        SwipeBackward = 4i32,
        ThumbTap = 5i32,
        Invalid = -1i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Node")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Node")]
    enum OVRPlugin_Node: i32 {
        EyeLeft = 0i32,
        EyeRight = 1i32,
        EyeCenter = 2i32,
        HandLeft = 3i32,
        HandRight = 4i32,
        TrackerZero = 5i32,
        TrackerOne = 6i32,
        TrackerTwo = 7i32,
        TrackerThree = 8i32,
        Head = 9i32,
        DeviceObjectZero = 10i32,
        TrackedKeyboard = 11i32,
        ControllerLeft = 12i32,
        ControllerRight = 13i32,
        Count = 14i32,
        None = -1i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_0_1_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_0_1_0", feature = "OVRPlugin+OVRP_0_1_0")]
    class OVRPlugin_OVRP_0_1_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetEyeTextureSize(eyeId: crate::GlobalNamespace::OVRPlugin_Eye) -> crate::GlobalNamespace::OVRPlugin_Sizei;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_0_1_1")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_0_1_1", feature = "OVRPlugin+OVRP_0_1_1")]
    class OVRPlugin_OVRP_0_1_1: __il::Il2CppObject {
        methods {
            static fn ovrp_SetOverlayQuad2(onTop: crate::GlobalNamespace::OVRPlugin_Bool, headLocked: crate::GlobalNamespace::OVRPlugin_Bool, texture: crate::System::IntPtr, device: crate::System::IntPtr, pose: crate::GlobalNamespace::OVRPlugin_Posef, scale: crate::GlobalNamespace::OVRPlugin_Vector3f) -> crate::GlobalNamespace::OVRPlugin_Bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_0_1_2")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_0_1_2", feature = "OVRPlugin+OVRP_0_1_2")]
    class OVRPlugin_OVRP_0_1_2: __il::Il2CppObject {
        methods {
            static fn ovrp_GetNodePose(nodeId: crate::GlobalNamespace::OVRPlugin_Node) -> crate::GlobalNamespace::OVRPlugin_Posef;
            static fn ovrp_SetControllerVibration(controllerMask: u32, frequency: f32, amplitude: f32) -> crate::GlobalNamespace::OVRPlugin_Bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_0_1_3")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_0_1_3", feature = "OVRPlugin+OVRP_0_1_3")]
    class OVRPlugin_OVRP_0_1_3: __il::Il2CppObject {
        methods {
            static fn ovrp_GetNodeAcceleration(nodeId: crate::GlobalNamespace::OVRPlugin_Node) -> crate::GlobalNamespace::OVRPlugin_Posef;
            static fn ovrp_GetNodeVelocity(nodeId: crate::GlobalNamespace::OVRPlugin_Node) -> crate::GlobalNamespace::OVRPlugin_Posef;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_0_5_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_0_5_0", feature = "OVRPlugin+OVRP_0_5_0")]
    class OVRPlugin_OVRP_0_5_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_0_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_0_0", feature = "OVRPlugin+OVRP_1_0_0")]
    class OVRPlugin_OVRP_1_0_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetTrackingCalibratedOrigin() -> crate::GlobalNamespace::OVRPlugin_Posef;
            static fn ovrp_GetTrackingOriginType() -> crate::GlobalNamespace::OVRPlugin_TrackingOrigin;
            static fn ovrp_RecenterTrackingOrigin(flags: u32) -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_SetTrackingOriginType(originType: crate::GlobalNamespace::OVRPlugin_TrackingOrigin) -> crate::GlobalNamespace::OVRPlugin_Bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_100_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_100_0", feature = "OVRPlugin+OVRP_1_100_0")]
    class OVRPlugin_OVRP_1_100_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetActionStatePose2(path: __il::Gc<__il::Il2CppString>, hand: crate::GlobalNamespace::OVRPlugin_Hand, value: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Posef>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetCurrentInteractionProfileName(hand: crate::GlobalNamespace::OVRPlugin_Hand, interactionProfile: crate::System::IntPtr) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_TriggerVibrationAction(actionName: __il::Gc<__il::Il2CppString>, hand: crate::GlobalNamespace::OVRPlugin_Hand, duration: f32, amplitude: f32) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_101_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_101_0", feature = "OVRPlugin+OVRP_1_101_0")]
    class OVRPlugin_OVRP_1_101_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_102_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_102_0", feature = "OVRPlugin+OVRP_1_102_0")]
    class OVRPlugin_OVRP_1_102_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_103_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_103_0", feature = "OVRPlugin+OVRP_1_103_0")]
    class OVRPlugin_OVRP_1_103_0: __il::Il2CppObject {
        methods {
            static fn ovrp_CancelFuture(future: u64) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetHandState3(stepId: crate::GlobalNamespace::OVRPlugin_Step, frameIndex: i32, hand: crate::GlobalNamespace::OVRPlugin_Hand, handState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_HandState3Internal>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_PollFuture(future: u64, state: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_FutureState>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_QuerySpaces2(queryInfo: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo2>, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetHandSkeletonVersion(handSkeletonVersion: crate::GlobalNamespace::OVRHandSkeletonVersion) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_ShareSpaces2(info: __il::ByRef<crate::GlobalNamespace::OVRPlugin_ShareSpacesInfo>, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_StartColocationAdvertisement(info: __il::ByRef<crate::GlobalNamespace::OVRPlugin_ColocationSessionStartAdvertisementInfo>, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_StartColocationDiscovery(requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_StopColocationAdvertisement(requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_StopColocationDiscovery(requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_104_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_104_0", feature = "OVRPlugin+OVRP_1_104_0")]
    class OVRPlugin_OVRP_1_104_0: __il::Il2CppObject {
        methods {
            static fn ovrp_CreateDynamicObjectTracker(tracker: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_DestroyDynamicObjectTracker(tracker: u64) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetDynamicObjectKeyboardSupported(value: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetDynamicObjectTrackerSupported(value: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetFaceTrackingVisemesSupported(faceTrackingVisemesSupported: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetFaceVisemesState(stepId: crate::GlobalNamespace::OVRPlugin_Step, frameIndex: i32, faceVisemesState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_FaceVisemesStateInternal>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetSpaceDynamicObjectData(space: __il::ByRefMut<u64>, data: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_DynamicObjectData>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetDynamicObjectTrackedClasses(tracker: u64, setInfo: __il::ByRef<crate::GlobalNamespace::OVRPlugin_DynamicObjectTrackedClassesSetInfo>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetExternalLayerDynresEnabled(enabled: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetFaceTrackingVisemesEnabled(enabled: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_105_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_105_0", feature = "OVRPlugin+OVRP_1_105_0")]
    class OVRPlugin_OVRP_1_105_0: __il::Il2CppObject {
        methods {
            static fn ovrp_QplMarkerStartForJoin(markerId: i32, joinId: __il::Gc<__il::Il2CppString>, cancelMarkerIfAppBackgrounded: crate::GlobalNamespace::OVRPlugin_Bool, instanceKey: i32, timestampMs: i64) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_106_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_106_0", feature = "OVRPlugin+OVRP_1_106_0")]
    class OVRPlugin_OVRP_1_106_0: __il::Il2CppObject {
        consts {
            OVRP_CONSENT_NOTIFICATION_MAX_LENGTH: i32 = 1024i32;
            OVRP_CONSENT_SETTINGS_CHANGE_MAX_LENGTH: i32 = 1024i32;
            OVRP_CONSENT_TEXT_MAX_LENGTH: i32 = 2048i32;
            OVRP_CONSENT_TITLE_MAX_LENGTH: i32 = 256i32;
        }
        methods {
            static fn ovrp_GetConsentMarkdownText(markdownText: crate::System::IntPtr) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetConsentNotificationMarkdownText(consentChangeLocationMarkdown: crate::System::IntPtr, markDownText: crate::System::IntPtr) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetConsentSettingsChangeText(consentSettingsChangeText: crate::System::IntPtr) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetConsentTitle(title: crate::System::IntPtr) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetHandTrackingState(stepId: crate::GlobalNamespace::OVRPlugin_Step, frameIndex: i32, hand: crate::GlobalNamespace::OVRPlugin_Hand, handState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_HandTrackingStateInternal>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetUnifiedConsent(toolId: i32) -> crate::GlobalNamespace::OVRPlugin_OptionalBool;
            static fn ovrp_IsConsentSettingsChangeEnabled(toolId: i32) -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_SaveUnifiedConsent(toolId: i32, consentValue: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SaveUnifiedConsentWithOlderVersion(toolId: i32, consentValue: crate::GlobalNamespace::OVRPlugin_Bool, consentVersion: i32) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SendMicrogestureHint() -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetNotificationShown(tool: i32) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_ShouldShowTelemetryConsentWindow(toolId: i32) -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_ShouldShowTelemetryNotification(toolId: i32) -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_UnityOpenXR_OnAppSpaceChange2(xrSpace: u64, spaceFlags: i32);
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_107_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_107_0", feature = "OVRPlugin+OVRP_1_107_0")]
    class OVRPlugin_OVRP_1_107_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_108_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_108_0", feature = "OVRPlugin+OVRP_1_108_0")]
    class OVRPlugin_OVRP_1_108_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_109_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_109_0", feature = "OVRPlugin+OVRP_1_109_0")]
    class OVRPlugin_OVRP_1_109_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_10_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_10_0", feature = "OVRPlugin+OVRP_1_10_0")]
    class OVRPlugin_OVRP_1_10_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_110_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_110_0", feature = "OVRPlugin+OVRP_1_110_0")]
    class OVRPlugin_OVRP_1_110_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_111_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_111_0", feature = "OVRPlugin+OVRP_1_111_0")]
    class OVRPlugin_OVRP_1_111_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_112_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_112_0", feature = "OVRPlugin+OVRP_1_112_0")]
    class OVRPlugin_OVRP_1_112_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_113_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_113_0", feature = "OVRPlugin+OVRP_1_113_0")]
    class OVRPlugin_OVRP_1_113_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_114_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_114_0", feature = "OVRPlugin+OVRP_1_114_0")]
    class OVRPlugin_OVRP_1_114_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_115_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_115_0", feature = "OVRPlugin+OVRP_1_115_0")]
    class OVRPlugin_OVRP_1_115_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_116_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_116_0", feature = "OVRPlugin+OVRP_1_116_0")]
    class OVRPlugin_OVRP_1_116_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_117_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_117_0", feature = "OVRPlugin+OVRP_1_117_0")]
    class OVRPlugin_OVRP_1_117_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_118_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_118_0", feature = "OVRPlugin+OVRP_1_118_0")]
    class OVRPlugin_OVRP_1_118_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_119_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_119_0", feature = "OVRPlugin+OVRP_1_119_0")]
    class OVRPlugin_OVRP_1_119_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_11_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_11_0", feature = "OVRPlugin+OVRP_1_11_0")]
    class OVRPlugin_OVRP_1_11_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetDesiredEyeTextureFormat() -> crate::GlobalNamespace::OVRPlugin_EyeTextureFormat;
            static fn ovrp_SetDesiredEyeTextureFormat(value: crate::GlobalNamespace::OVRPlugin_EyeTextureFormat) -> crate::GlobalNamespace::OVRPlugin_Bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_120_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_120_0", feature = "OVRPlugin+OVRP_1_120_0")]
    class OVRPlugin_OVRP_1_120_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_121_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_121_0", feature = "OVRPlugin+OVRP_1_121_0")]
    class OVRPlugin_OVRP_1_121_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_122_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_122_0", feature = "OVRPlugin+OVRP_1_122_0")]
    class OVRPlugin_OVRP_1_122_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_123_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_123_0", feature = "OVRPlugin+OVRP_1_123_0")]
    class OVRPlugin_OVRP_1_123_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_124_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_124_0", feature = "OVRPlugin+OVRP_1_124_0")]
    class OVRPlugin_OVRP_1_124_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_125_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_125_0", feature = "OVRPlugin+OVRP_1_125_0")]
    class OVRPlugin_OVRP_1_125_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_126_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_126_0", feature = "OVRPlugin+OVRP_1_126_0")]
    class OVRPlugin_OVRP_1_126_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_127_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_127_0", feature = "OVRPlugin+OVRP_1_127_0")]
    class OVRPlugin_OVRP_1_127_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_128_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_128_0", feature = "OVRPlugin+OVRP_1_128_0")]
    class OVRPlugin_OVRP_1_128_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_129_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_129_0", feature = "OVRPlugin+OVRP_1_129_0")]
    class OVRPlugin_OVRP_1_129_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_12_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_12_0", feature = "OVRPlugin+OVRP_1_12_0")]
    class OVRPlugin_OVRP_1_12_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetAppFramerate() -> f32;
            static fn ovrp_GetControllerState2(controllerMask: u32) -> crate::GlobalNamespace::OVRPlugin_ControllerState2;
            static fn ovrp_GetNodePoseState(stepId: crate::GlobalNamespace::OVRPlugin_Step, nodeId: crate::GlobalNamespace::OVRPlugin_Node) -> crate::GlobalNamespace::OVRPlugin_PoseStatef;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_15_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_15_0", feature = "OVRPlugin+OVRP_1_15_0")]
    class OVRPlugin_OVRP_1_15_0: __il::Il2CppObject {
        consts {
            OVRP_EXTERNAL_CAMERA_NAME_SIZE: i32 = 32i32;
        }
        methods {
            static fn ovrp_CalculateLayerDesc(shape: crate::GlobalNamespace::OVRPlugin_OverlayShape, layout: crate::GlobalNamespace::OVRPlugin_LayerLayout, textureSize: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Sizei>, mipLevels: i32, sampleCount: i32, format: crate::GlobalNamespace::OVRPlugin_EyeTextureFormat, layerFlags: i32, layerDesc: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_LayerDesc>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_EnqueueDestroyLayer(layerId: crate::System::IntPtr) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_EnqueueSetupLayer(desc: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_LayerDesc>, layerId: crate::System::IntPtr) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_EnqueueSubmitLayer(flags: u32, textureLeft: crate::System::IntPtr, textureRight: crate::System::IntPtr, layerId: i32, frameIndex: i32, pose: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Posef>, scale: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Vector3f>, layerIndex: i32) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetExternalCameraCount(cameraCount: __il::ByRefMut<i32>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetExternalCameraExtrinsics(cameraId: i32, cameraExtrinsics: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_CameraExtrinsics>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetExternalCameraIntrinsics(cameraId: i32, cameraIntrinsics: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_CameraIntrinsics>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetExternalCameraName(cameraId: i32, cameraName: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetEyeTextureArrayEnabled() -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_GetLayerTexturePtr(layerId: i32, stage: i32, eyeId: crate::GlobalNamespace::OVRPlugin_Eye, textureHandle: __il::ByRefMut<crate::System::IntPtr>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetLayerTextureStageCount(layerId: i32, layerTextureStageCount: __il::ByRefMut<i32>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetMixedRealityInitialized() -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_GetNodeFrustum2(nodeId: crate::GlobalNamespace::OVRPlugin_Node, nodeFrustum: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Frustumf2>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_InitializeMixedReality() -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_ShutdownMixedReality() -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_UpdateExternalCamera() -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_16_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_16_0", feature = "OVRPlugin+OVRP_1_16_0")]
    class OVRPlugin_OVRP_1_16_0: __il::Il2CppObject {
        methods {
            static fn ovrp_CloseCameraDevice(cameraDevice: crate::GlobalNamespace::OVRPlugin_CameraDevice) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetCameraDeviceColorFrameBgraPixels(cameraDevice: crate::GlobalNamespace::OVRPlugin_CameraDevice, colorFrameBgraPixels: __il::ByRefMut<crate::System::IntPtr>, colorFrameRowPitch: __il::ByRefMut<i32>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetCameraDeviceColorFrameSize(cameraDevice: crate::GlobalNamespace::OVRPlugin_CameraDevice, colorFrameSize: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Sizei>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetControllerState4(controllerMask: u32, controllerState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_ControllerState4>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_HasCameraDeviceOpened(cameraDevice: crate::GlobalNamespace::OVRPlugin_CameraDevice) -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_IsCameraDeviceAvailable(cameraDevice: crate::GlobalNamespace::OVRPlugin_CameraDevice) -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_IsCameraDeviceColorFrameAvailable(cameraDevice: crate::GlobalNamespace::OVRPlugin_CameraDevice) -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_OpenCameraDevice(cameraDevice: crate::GlobalNamespace::OVRPlugin_CameraDevice) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetCameraDevicePreferredColorFrameSize(cameraDevice: crate::GlobalNamespace::OVRPlugin_CameraDevice, preferredColorFrameSize: crate::GlobalNamespace::OVRPlugin_Sizei) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_UpdateCameraDevices() -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_17_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_17_0", feature = "OVRPlugin+OVRP_1_17_0")]
    class OVRPlugin_OVRP_1_17_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_18_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_18_0", feature = "OVRPlugin+OVRP_1_18_0")]
    class OVRPlugin_OVRP_1_18_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetAppHasInputFocus(appHasInputFocus: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetHandNodePoseStateLatency(latencyInSeconds: __il::ByRefMut<f64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetHandNodePoseStateLatency(latencyInSeconds: f64) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_19_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_19_0", feature = "OVRPlugin+OVRP_1_19_0")]
    class OVRPlugin_OVRP_1_19_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_1_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_1_0", feature = "OVRPlugin+OVRP_1_1_0")]
    class OVRPlugin_OVRP_1_1_0: __il::Il2CppObject {
        methods {
            static fn _ovrp_GetAppLatencyTimings() -> crate::System::IntPtr;
            static fn _ovrp_GetNativeSDKVersion() -> crate::System::IntPtr;
            static fn _ovrp_GetSystemProductName() -> crate::System::IntPtr;
            static fn _ovrp_GetVersion() -> crate::System::IntPtr;
            static fn ovrp_GetAppHasVrFocus() -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_GetAppLatencyTimings() -> __il::Gc<__il::Il2CppString>;
            static fn ovrp_GetAppMonoscopic() -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_GetAppShouldQuit() -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_GetAppShouldRecenter() -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_GetAudioInId() -> crate::System::IntPtr;
            static fn ovrp_GetAudioOutId() -> crate::System::IntPtr;
            static fn ovrp_GetControllerState(controllerMask: u32) -> crate::GlobalNamespace::OVRPlugin_ControllerState;
            static fn ovrp_GetEyeTextureScale() -> f32;
            static fn ovrp_GetInitialized() -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_GetNativeSDKVersion() -> __il::Gc<__il::Il2CppString>;
            static fn ovrp_GetNodeFrustum(nodeId: crate::GlobalNamespace::OVRPlugin_Node) -> crate::GlobalNamespace::OVRPlugin_Frustumf;
            static fn ovrp_GetNodeOrientationTracked(nodeId: crate::GlobalNamespace::OVRPlugin_Node) -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_GetNodePositionTracked(nodeId: crate::GlobalNamespace::OVRPlugin_Node) -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_GetNodePresent(nodeId: crate::GlobalNamespace::OVRPlugin_Node) -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_GetSystemBatteryLevel() -> f32;
            static fn ovrp_GetSystemBatteryStatus() -> crate::GlobalNamespace::OVRPlugin_BatteryStatus;
            static fn ovrp_GetSystemBatteryTemperature() -> f32;
            static fn ovrp_GetSystemCpuLevel() -> i32;
            static fn ovrp_GetSystemDisplayFrequency() -> f32;
            static fn ovrp_GetSystemGpuLevel() -> i32;
            static fn ovrp_GetSystemPowerSavingMode() -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_GetSystemProductName() -> __il::Gc<__il::Il2CppString>;
            static fn ovrp_GetSystemVSyncCount() -> i32;
            static fn ovrp_GetSystemVolume() -> f32;
            static fn ovrp_GetTrackingOrientationEnabled() -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_GetTrackingOrientationSupported() -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_GetTrackingPositionEnabled() -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_GetTrackingPositionSupported() -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_GetUserEyeDepth() -> f32;
            static fn ovrp_GetUserEyeHeight() -> f32;
            static fn ovrp_GetUserIPD() -> f32;
            static fn ovrp_GetUserPresent() -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_GetVersion() -> __il::Gc<__il::Il2CppString>;
            static fn ovrp_SetAppMonoscopic(value: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_SetEyeTextureScale(value: f32) -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_SetSystemCpuLevel(value: i32) -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_SetSystemGpuLevel(value: i32) -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_SetTrackingOrientationEnabled(value: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_SetTrackingPositionEnabled(value: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_SetUserEyeDepth(value: f32) -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_SetUserEyeHeight(value: f32) -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_SetUserIPD(value: f32) -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_ShowSystemUI(ui: crate::GlobalNamespace::OVRPlugin_PlatformUI) -> crate::GlobalNamespace::OVRPlugin_Bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_21_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_21_0", feature = "OVRPlugin+OVRP_1_21_0")]
    class OVRPlugin_OVRP_1_21_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetAppAsymmetricFov(useAsymmetricFov: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetGPUUtilLevel(gpuUtil: __il::ByRefMut<f32>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetGPUUtilSupported(gpuUtilSupported: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetSystemDisplayAvailableFrequencies(systemDisplayAvailableFrequencies: crate::System::IntPtr, numFrequencies: __il::ByRefMut<i32>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetSystemDisplayFrequency2(systemDisplayFrequency: __il::ByRefMut<f32>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetTiledMultiResLevel(level: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_FoveatedRenderingLevel>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetTiledMultiResSupported(foveationSupported: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetSystemDisplayFrequency(requestedFrequency: f32) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetTiledMultiResLevel(level: crate::GlobalNamespace::OVRPlugin_FoveatedRenderingLevel) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_28_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_28_0", feature = "OVRPlugin+OVRP_1_28_0")]
    class OVRPlugin_OVRP_1_28_0: __il::Il2CppObject {
        methods {
            static fn ovrp_EnqueueSetupLayer2(desc: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_LayerDesc>, compositionDepth: i32, layerId: crate::System::IntPtr) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetDominantHand(dominantHand: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Handedness>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SendEvent(name: __il::Gc<__il::Il2CppString>, param: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_29_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_29_0", feature = "OVRPlugin+OVRP_1_29_0")]
    class OVRPlugin_OVRP_1_29_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetHeadPoseModifier(relativeRotation: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Quatf>, relativeTranslation: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Vector3f>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetLayerAndroidSurfaceObject(layerId: i32, surfaceObject: __il::ByRefMut<crate::System::IntPtr>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetNodePoseStateRaw(stepId: crate::GlobalNamespace::OVRPlugin_Step, frameIndex: i32, nodeId: crate::GlobalNamespace::OVRPlugin_Node, nodePoseState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_PoseStatef>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetHeadPoseModifier(relativeRotation: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Quatf>, relativeTranslation: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Vector3f>) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_2_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_2_0", feature = "OVRPlugin+OVRP_1_2_0")]
    class OVRPlugin_OVRP_1_2_0: __il::Il2CppObject {
        methods {
            static fn ovrp_SetSystemVSyncCount(vsyncCount: i32) -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrpi_SetTrackingCalibratedOrigin() -> crate::GlobalNamespace::OVRPlugin_Bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_30_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_30_0", feature = "OVRPlugin+OVRP_1_30_0")]
    class OVRPlugin_OVRP_1_30_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetCurrentTrackingTransformPose(trackingTransformPose: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Posef>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetPerfMetricsFloat(perfMetrics: crate::GlobalNamespace::OVRPlugin_PerfMetrics, value: __il::ByRefMut<f32>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetPerfMetricsInt(perfMetrics: crate::GlobalNamespace::OVRPlugin_PerfMetrics, value: __il::ByRefMut<i32>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetTrackingTransformRawPose(trackingTransformRawPose: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Posef>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_IsPerfMetricsSupported(perfMetrics: crate::GlobalNamespace::OVRPlugin_PerfMetrics, isSupported: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SendEvent2(name: __il::Gc<__il::Il2CppString>, param: __il::Gc<__il::Il2CppString>, source: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_31_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_31_0", feature = "OVRPlugin+OVRP_1_31_0")]
    class OVRPlugin_OVRP_1_31_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetTimeInSeconds(value: __il::ByRefMut<f64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetColorScaleAndOffset(colorScale: crate::UnityEngine::Vector4, colorOffset: crate::UnityEngine::Vector4, applyToAllLayers: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_32_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_32_0", feature = "OVRPlugin+OVRP_1_32_0")]
    class OVRPlugin_OVRP_1_32_0: __il::Il2CppObject {
        methods {
            static fn ovrp_AddCustomMetadata(name: __il::Gc<__il::Il2CppString>, param: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_34_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_34_0", feature = "OVRPlugin+OVRP_1_34_0")]
    class OVRPlugin_OVRP_1_34_0: __il::Il2CppObject {
        methods {
            static fn ovrp_EnqueueSubmitLayer2(flags: u32, textureLeft: crate::System::IntPtr, textureRight: crate::System::IntPtr, layerId: i32, frameIndex: i32, pose: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Posef>, scale: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Vector3f>, layerIndex: i32, overrideTextureRectMatrix: crate::GlobalNamespace::OVRPlugin_Bool, textureRectMatrix: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_TextureRectMatrixf>, overridePerLayerColorScaleAndOffset: crate::GlobalNamespace::OVRPlugin_Bool, colorScale: __il::ByRefMut<crate::UnityEngine::Vector4>, colorOffset: __il::ByRefMut<crate::UnityEngine::Vector4>) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_35_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_35_0", feature = "OVRPlugin+OVRP_1_35_0")]
    class OVRPlugin_OVRP_1_35_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_36_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_36_0", feature = "OVRPlugin+OVRP_1_36_0")]
    class OVRPlugin_OVRP_1_36_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_37_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_37_0", feature = "OVRPlugin+OVRP_1_37_0")]
    class OVRPlugin_OVRP_1_37_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_38_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_38_0", feature = "OVRPlugin+OVRP_1_38_0")]
    class OVRPlugin_OVRP_1_38_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetNodeOrientationValid(nodeId: crate::GlobalNamespace::OVRPlugin_Node, nodeOrientationValid: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetNodePositionValid(nodeId: crate::GlobalNamespace::OVRPlugin_Node, nodePositionValid: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetTrackingTransformRelativePose(trackingTransformRelativePose: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Posef>, trackingOrigin: crate::GlobalNamespace::OVRPlugin_TrackingOrigin) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_EncodeMrcFrame(rawBuffer: crate::System::IntPtr, audioDataPtr: crate::System::IntPtr, audioDataLen: i32, audioChannels: i32, timestamp: f64, outSyncId: __il::ByRefMut<i32>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_EncodeMrcFrameWithDualTextures(backgroundTextureHandle: crate::System::IntPtr, foregroundTextureHandle: crate::System::IntPtr, audioData: crate::System::IntPtr, audioDataLen: i32, audioChannels: i32, timestamp: f64, outSyncId: __il::ByRefMut<i32>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_GetInitialized(initialized: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_GetMrcActivationMode(activationMode: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Media_MrcActivationMode>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_GetMrcAudioSampleRate(sampleRate: __il::ByRefMut<i32>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_GetMrcFrameImageFlipped(flipped: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_GetMrcFrameSize(frameWidth: __il::ByRefMut<i32>, frameHeight: __il::ByRefMut<i32>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_GetMrcInputVideoBufferType(inputVideoBufferType: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Media_InputVideoBufferType>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_Initialize() -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_IsMrcActivated(mrcActivated: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_IsMrcEnabled(mrcEnabled: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_SetMrcActivationMode(activationMode: crate::GlobalNamespace::OVRPlugin_Media_MrcActivationMode) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_SetMrcAudioSampleRate(sampleRate: i32) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_SetMrcFrameImageFlipped(flipped: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_SetMrcFrameSize(frameWidth: i32, frameHeight: i32) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_SetMrcInputVideoBufferType(inputVideoBufferType: crate::GlobalNamespace::OVRPlugin_Media_InputVideoBufferType) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_Shutdown() -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_SyncMrcFrame(syncId: i32) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_Update() -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_UseMrcDebugCamera(useMrcDebugCamera: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetDeveloperMode(active: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_39_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_39_0", feature = "OVRPlugin+OVRP_1_39_0")]
    class OVRPlugin_OVRP_1_39_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_3_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_3_0", feature = "OVRPlugin+OVRP_1_3_0")]
    class OVRPlugin_OVRP_1_3_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetEyeOcclusionMeshEnabled() -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_GetSystemHeadphonesPresent() -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_SetEyeOcclusionMeshEnabled(value: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_40_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_40_0", feature = "OVRPlugin+OVRP_1_40_0")]
    class OVRPlugin_OVRP_1_40_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_41_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_41_0", feature = "OVRPlugin+OVRP_1_41_0")]
    class OVRPlugin_OVRP_1_41_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_42_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_42_0", feature = "OVRPlugin+OVRP_1_42_0")]
    class OVRPlugin_OVRP_1_42_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetAdaptiveGpuPerformanceScale2(adaptiveGpuPerformanceScale: __il::ByRefMut<f32>) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_43_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_43_0", feature = "OVRPlugin+OVRP_1_43_0")]
    class OVRPlugin_OVRP_1_43_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_44_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_44_0", feature = "OVRPlugin+OVRP_1_44_0")]
    class OVRPlugin_OVRP_1_44_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetHandState(stepId: crate::GlobalNamespace::OVRPlugin_Step, hand: crate::GlobalNamespace::OVRPlugin_Hand, handState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_HandStateInternal>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetHandTrackingEnabled(handTrackingEnabled: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetLocalTrackingSpaceRecenterCount(recenterCount: __il::ByRefMut<i32>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetMesh(meshType: crate::GlobalNamespace::OVRPlugin_MeshType, meshPtr: crate::System::IntPtr) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetSkeleton(skeletonType: crate::GlobalNamespace::OVRPlugin_SkeletonType, skeleton: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Skeleton>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetUseOverriddenExternalCameraFov(cameraId: i32, useOverriddenFov: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetUseOverriddenExternalCameraStaticPose(cameraId: i32, useOverriddenStaticPose: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_OverrideExternalCameraFov(cameraId: i32, useOverriddenFov: crate::GlobalNamespace::OVRPlugin_Bool, fov: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Fovf>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_OverrideExternalCameraStaticPose(cameraId: i32, useOverriddenPose: crate::GlobalNamespace::OVRPlugin_Bool, poseInStageOrigin: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Posef>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_ResetDefaultExternalCamera() -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetDefaultExternalCamera(cameraName: __il::Gc<__il::Il2CppString>, cameraIntrinsics: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_CameraIntrinsics>, cameraExtrinsics: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_CameraExtrinsics>) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_45_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_45_0", feature = "OVRPlugin+OVRP_1_45_0")]
    class OVRPlugin_OVRP_1_45_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetSystemHmd3DofModeEnabled(enabled: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_SetAvailableQueueIndexVulkan(queueIndexVk: u32) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_46_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_46_0", feature = "OVRPlugin+OVRP_1_46_0")]
    class OVRPlugin_OVRP_1_46_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetTiledMultiResDynamic(isDynamic: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetTiledMultiResDynamic(isDynamic: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_47_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_47_0", feature = "OVRPlugin+OVRP_1_47_0")]
    class OVRPlugin_OVRP_1_47_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_48_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_48_0", feature = "OVRPlugin+OVRP_1_48_0")]
    class OVRPlugin_OVRP_1_48_0: __il::Il2CppObject {
        methods {
            static fn ovrp_SetExternalCameraProperties(cameraName: __il::Gc<__il::Il2CppString>, cameraIntrinsics: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_CameraIntrinsics>, cameraExtrinsics: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_CameraExtrinsics>) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_49_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_49_0", feature = "OVRPlugin+OVRP_1_49_0")]
    class OVRPlugin_OVRP_1_49_0: __il::Il2CppObject {
        consts {
            OVRP_ANCHOR_NAME_SIZE: i32 = 32i32;
        }
        methods {
            static fn ovrp_GetHmdColorDesc(colorSpace: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_ColorSpace>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_CreateCustomCameraAnchor(anchorName: crate::System::IntPtr, anchorHandle: __il::ByRefMut<crate::System::IntPtr>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_DestroyCustomCameraAnchor(anchorHandle: crate::System::IntPtr) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_EncodeMrcFrameDualTexturesWithPoseTime(backgroundTextureHandle: crate::System::IntPtr, foregroundTextureHandle: crate::System::IntPtr, audioData: crate::System::IntPtr, audioDataLen: i32, audioChannels: i32, timestamp: f64, poseTime: f64, outSyncId: __il::ByRefMut<i32>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_EncodeMrcFrameWithPoseTime(rawBuffer: crate::System::IntPtr, audioDataPtr: crate::System::IntPtr, audioDataLen: i32, audioChannels: i32, timestamp: f64, poseTime: f64, outSyncId: __il::ByRefMut<i32>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_EnumerateCameraAnchorHandles(anchorCount: __il::ByRefMut<i32>, CameraAnchorHandle: __il::ByRefMut<crate::System::IntPtr>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_GetCameraAnchorHandle(anchorName: crate::System::IntPtr, anchorHandle: __il::ByRefMut<crate::System::IntPtr>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_GetCameraAnchorName(anchorHandle: crate::System::IntPtr, cameraName: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_GetCameraAnchorType(anchorHandle: crate::System::IntPtr, anchorType: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_CameraAnchorType>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_GetCameraMinMaxDistance(anchorHandle: crate::System::IntPtr, minDistance: __il::ByRefMut<f64>, maxDistance: __il::ByRefMut<f64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_GetCurrentCameraAnchorHandle(anchorHandle: __il::ByRefMut<crate::System::IntPtr>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_GetCustomCameraAnchorPose(anchorHandle: crate::System::IntPtr, pose: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Posef>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_SetCameraMinMaxDistance(anchorHandle: crate::System::IntPtr, minDistance: f64, maxDistance: f64) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_SetCustomCameraAnchorPose(anchorHandle: crate::System::IntPtr, pose: crate::GlobalNamespace::OVRPlugin_Posef) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_SetHeadsetControllerPose(headsetPose: crate::GlobalNamespace::OVRPlugin_Posef, leftControllerPose: crate::GlobalNamespace::OVRPlugin_Posef, rightControllerPose: crate::GlobalNamespace::OVRPlugin_Posef) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetClientColorDesc(colorSpace: crate::GlobalNamespace::OVRPlugin_ColorSpace) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_50_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_50_0", feature = "OVRPlugin+OVRP_1_50_0")]
    class OVRPlugin_OVRP_1_50_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_51_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_51_0", feature = "OVRPlugin+OVRP_1_51_0")]
    class OVRPlugin_OVRP_1_51_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_52_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_52_0", feature = "OVRPlugin+OVRP_1_52_0")]
    class OVRPlugin_OVRP_1_52_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_53_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_53_0", feature = "OVRPlugin+OVRP_1_53_0")]
    class OVRPlugin_OVRP_1_53_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_54_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_54_0", feature = "OVRPlugin+OVRP_1_54_0")]
    class OVRPlugin_OVRP_1_54_0: __il::Il2CppObject {
        methods {
            static fn ovrp_Media_SetPlatformInitialized() -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_55_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_55_0", feature = "OVRPlugin+OVRP_1_55_0")]
    class OVRPlugin_OVRP_1_55_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetNativeOpenXRHandles(xrInstance: __il::ByRefMut<u64>, xrSession: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetNativeXrApiType(xrApi: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_XrApi>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetSkeleton2(skeletonType: crate::GlobalNamespace::OVRPlugin_SkeletonType, skeleton: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Skeleton2Internal>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_PollEvent(eventDataBuffer: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_EventDataBuffer>) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_55_1")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_55_1", feature = "OVRPlugin+OVRP_1_55_1")]
    class OVRPlugin_OVRP_1_55_1: __il::Il2CppObject {
        methods {
            static fn ovrp_PollEvent2(eventType: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_EventType>, eventData: __il::ByRefMut<crate::System::IntPtr>) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_56_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_56_0", feature = "OVRPlugin+OVRP_1_56_0")]
    class OVRPlugin_OVRP_1_56_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_57_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_57_0", feature = "OVRPlugin+OVRP_1_57_0")]
    class OVRPlugin_OVRP_1_57_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetEyeFovPremultipliedAlphaMode(enabled: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_GetPlatformCameraMode(platformCameraMode: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Media_PlatformCameraMode>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_SetPlatformCameraMode(platformCameraMode: crate::GlobalNamespace::OVRPlugin_Media_PlatformCameraMode) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetEyeFovPremultipliedAlphaMode(enabled: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetKeyboardOverlayUV(uv: crate::GlobalNamespace::OVRPlugin_Vector2f) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_58_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_58_0", feature = "OVRPlugin+OVRP_1_58_0")]
    class OVRPlugin_OVRP_1_58_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_59_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_59_0", feature = "OVRPlugin+OVRP_1_59_0")]
    class OVRPlugin_OVRP_1_59_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_5_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_5_0", feature = "OVRPlugin+OVRP_1_5_0")]
    class OVRPlugin_OVRP_1_5_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetSystemRegion() -> crate::GlobalNamespace::OVRPlugin_SystemRegion;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_60_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_60_0", feature = "OVRPlugin+OVRP_1_60_0")]
    class OVRPlugin_OVRP_1_60_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_61_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_61_0", feature = "OVRPlugin+OVRP_1_61_0")]
    class OVRPlugin_OVRP_1_61_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_62_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_62_0", feature = "OVRPlugin+OVRP_1_62_0")]
    class OVRPlugin_OVRP_1_62_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_63_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_63_0", feature = "OVRPlugin+OVRP_1_63_0")]
    class OVRPlugin_OVRP_1_63_0: __il::Il2CppObject {
        methods {
            static fn ovrp_AddInsightPassthroughSurfaceGeometry(layerId: i32, meshHandle: u64, T_world_model: crate::UnityEngine::Matrix4x4, geometryInstanceHandle: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_CreateInsightTriangleMesh(layerId: i32, vertices: crate::System::IntPtr, vertexCount: i32, triangles: crate::System::IntPtr, triangleCount: i32, meshHandle: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_DestroyInsightPassthroughGeometryInstance(geometryInstanceHandle: u64) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_DestroyInsightTriangleMesh(meshHandle: u64) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetInsightPassthroughInitialized() -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_InitializeInsightPassthrough() -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetInsightPassthroughStyle(layerId: i32, style: crate::GlobalNamespace::OVRPlugin_InsightPassthroughStyle) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_ShutdownInsightPassthrough() -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_UpdateInsightPassthroughGeometryTransform(geometryInstanceHandle: u64, T_world_model: crate::UnityEngine::Matrix4x4) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_64_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_64_0", feature = "OVRPlugin+OVRP_1_64_0")]
    class OVRPlugin_OVRP_1_64_0: __il::Il2CppObject {
        methods {
            static fn ovrp_LocateSpace(location: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Posef>, space: __il::ByRefMut<u64>, trackingOrigin: crate::GlobalNamespace::OVRPlugin_TrackingOrigin) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_65_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_65_0", feature = "OVRPlugin+OVRP_1_65_0")]
    class OVRPlugin_OVRP_1_65_0: __il::Il2CppObject {
        methods {
            static fn ovrp_DestroySpace(space: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_KtxDestroy(texture: crate::System::IntPtr) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_KtxGetTextureData(texture: crate::System::IntPtr, data: crate::System::IntPtr, bufferSize: u32) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_KtxLoadFromMemory(data: __il::ByRefMut<crate::System::IntPtr>, length: u32, texture: __il::ByRefMut<crate::System::IntPtr>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_KtxTextureHeight(texture: crate::System::IntPtr, height: __il::ByRefMut<u32>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_KtxTextureSize(texture: crate::System::IntPtr, _cordl_size: __il::ByRefMut<u32>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_KtxTextureWidth(texture: crate::System::IntPtr, width: __il::ByRefMut<u32>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_KtxTranscode(texture: crate::System::IntPtr, format: u32) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_66_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_66_0", feature = "OVRPlugin+OVRP_1_66_0")]
    class OVRPlugin_OVRP_1_66_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetInsightPassthroughInitializationState() -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_Media_IsCastingToRemoteClient(isCasting: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_67_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_67_0", feature = "OVRPlugin+OVRP_1_67_0")]
    class OVRPlugin_OVRP_1_67_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_68_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_68_0", feature = "OVRPlugin+OVRP_1_68_0")]
    class OVRPlugin_OVRP_1_68_0: __il::Il2CppObject {
        consts {
            OVRP_RENDER_MODEL_MAX_NAME_LENGTH: i32 = 64i32;
            OVRP_RENDER_MODEL_MAX_PATH_LENGTH: i32 = 256i32;
        }
        methods {
            static fn ovrp_GetKeyboardState(stepId: crate::GlobalNamespace::OVRPlugin_Step, frameIndex: i32, keyboardState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_KeyboardState>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetRenderModelPaths(index: u32, path: crate::System::IntPtr) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetRenderModelProperties(path: __il::Gc<__il::Il2CppString>, properties: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_RenderModelPropertiesInternal>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetSystemKeyboardDescription(keyboardQueryFlags: crate::GlobalNamespace::OVRPlugin_TrackedKeyboardQueryFlags, keyboardDescription: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_KeyboardDescription>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_LoadRenderModel(modelKey: u64, bufferInputCapacity: u32, bufferCountOutput: __il::ByRefMut<u32>, buffer: crate::System::IntPtr) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetInsightPassthroughKeyboardHandsIntensity(layerId: i32, intensity: crate::GlobalNamespace::OVRPlugin_InsightPassthroughKeyboardHandsIntensity) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_StartKeyboardTracking(trackedKeyboardId: u64) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_StopKeyboardTracking() -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_69_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_69_0", feature = "OVRPlugin+OVRP_1_69_0")]
    class OVRPlugin_OVRP_1_69_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetNodePoseStateImmediate(nodeId: crate::GlobalNamespace::OVRPlugin_Node, nodePoseState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_PoseStatef>) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_6_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_6_0", feature = "OVRPlugin+OVRP_1_6_0")]
    class OVRPlugin_OVRP_1_6_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetAppCpuStartToGpuEndTime() -> f32;
            static fn ovrp_GetControllerHapticsDesc(controllerMask: u32) -> crate::GlobalNamespace::OVRPlugin_HapticsDesc;
            static fn ovrp_GetControllerHapticsState(controllerMask: u32) -> crate::GlobalNamespace::OVRPlugin_HapticsState;
            static fn ovrp_GetEyeRecommendedResolutionScale() -> f32;
            static fn ovrp_GetSystemRecommendedMSAALevel() -> i32;
            static fn ovrp_GetTrackingIPDEnabled() -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_SetControllerHaptics(controllerMask: u32, hapticsBuffer: crate::GlobalNamespace::OVRPlugin_HapticsBuffer) -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_SetOverlayQuad3(flags: u32, textureLeft: crate::System::IntPtr, textureRight: crate::System::IntPtr, device: crate::System::IntPtr, pose: crate::GlobalNamespace::OVRPlugin_Posef, scale: crate::GlobalNamespace::OVRPlugin_Vector3f, layerIndex: i32) -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_SetTrackingIPDEnabled(value: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_70_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_70_0", feature = "OVRPlugin+OVRP_1_70_0")]
    class OVRPlugin_OVRP_1_70_0: __il::Il2CppObject {
        methods {
            static fn ovrp_SetLogCallback2(logCallback: __il::Gc<crate::GlobalNamespace::OVRPlugin_LogCallback2DelegateType>) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_71_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_71_0", feature = "OVRPlugin+OVRP_1_71_0")]
    class OVRPlugin_OVRP_1_71_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetSuggestedCpuPerformanceLevel(perfLevel: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_ProcessorPerformanceLevel>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetSuggestedGpuPerformanceLevel(perfLevel: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_ProcessorPerformanceLevel>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_IsInsightPassthroughSupported(supported: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetSuggestedCpuPerformanceLevel(perfLevel: crate::GlobalNamespace::OVRPlugin_ProcessorPerformanceLevel) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetSuggestedGpuPerformanceLevel(perfLevel: crate::GlobalNamespace::OVRPlugin_ProcessorPerformanceLevel) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_UnityOpenXR_HookGetInstanceProcAddr(func: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn ovrp_UnityOpenXR_OnAppSpaceChange(xrSpace: u64);
            static fn ovrp_UnityOpenXR_OnInstanceCreate(xrInstance: u64) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_UnityOpenXR_OnInstanceDestroy(xrInstance: u64);
            static fn ovrp_UnityOpenXR_OnSessionBegin(xrSession: u64);
            static fn ovrp_UnityOpenXR_OnSessionCreate(xrSession: u64);
            static fn ovrp_UnityOpenXR_OnSessionDestroy(xrSession: u64);
            static fn ovrp_UnityOpenXR_OnSessionEnd(xrSession: u64);
            static fn ovrp_UnityOpenXR_OnSessionExiting(xrSession: u64);
            static fn ovrp_UnityOpenXR_OnSessionStateChange(oldState: i32, newState: i32);
            static fn ovrp_UnityOpenXR_SetClientVersion(majorVersion: i32, minorVersion: i32, patchVersion: i32);
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_72_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_72_0", feature = "OVRPlugin+OVRP_1_72_0")]
    class OVRPlugin_OVRP_1_72_0: __il::Il2CppObject {
        methods {
            static fn ovrp_CreateSpatialAnchor(createInfo: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_SpatialAnchorCreateInfo>, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_EnumerateSpaceSupportedComponents_Il2CppArray0(space: __il::ByRefMut<u64>, componentTypesCapacityInput: u32, componentTypesCountOutput: __il::ByRefMut<u32>, componentTypes: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_SpaceComponentType>>) -> crate::GlobalNamespace::OVRPlugin_Result = "ovrp_EnumerateSpaceSupportedComponents";
            static fn ovrp_EnumerateSpaceSupportedComponents_Il2CppObject1(space: __il::ByRefMut<u64>, componentTypesCapacityInput: u32, componentTypesCountOutput: __il::ByRefMut<u32>, componentTypes: __il::Gc<__il::Il2CppObject>) -> crate::GlobalNamespace::OVRPlugin_Result = "ovrp_EnumerateSpaceSupportedComponents";
            static fn ovrp_EraseSpace(space: __il::ByRefMut<u64>, location: crate::GlobalNamespace::OVRPlugin_SpaceStorageLocation, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetSpaceBoundary2D(space: __il::ByRefMut<u64>, boundaryInternal: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_PolygonalBoundary2DInternal>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetSpaceBoundingBox2D(space: __il::ByRefMut<u64>, rect: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Rectf>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetSpaceBoundingBox3D(space: __il::ByRefMut<u64>, bounds: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Boundsf>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetSpaceComponentStatus(space: __il::ByRefMut<u64>, componentType: crate::GlobalNamespace::OVRPlugin_SpaceComponentType, enabled: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>, changePending: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetSpaceContainer(space: __il::ByRefMut<u64>, containerInternal: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_SpaceContainerInternal>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetSpaceRoomLayout(space: __il::ByRefMut<u64>, roomLayoutInternal: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_RoomLayoutInternal>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetSpaceSemanticLabels(space: __il::ByRefMut<u64>, labelsInternal: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_SpaceSemanticLabelInternal>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_QuerySpaces(queryInfo: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo>, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_RequestSceneCapture(request: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_SceneCaptureRequestInternal>, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_RetrieveSpaceQueryResults(requestId: __il::ByRefMut<u64>, resultCapacityInput: u32, resultCountOutput: __il::ByRefMut<u32>, results: crate::System::IntPtr) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SaveSpace(space: __il::ByRefMut<u64>, location: crate::GlobalNamespace::OVRPlugin_SpaceStorageLocation, mode: crate::GlobalNamespace::OVRPlugin_SpaceStoragePersistenceMode, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetSpaceComponentStatus(space: __il::ByRefMut<u64>, componentType: crate::GlobalNamespace::OVRPlugin_SpaceComponentType, enable: crate::GlobalNamespace::OVRPlugin_Bool, timeout: f64, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_73_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_73_0", feature = "OVRPlugin+OVRP_1_73_0")]
    class OVRPlugin_OVRP_1_73_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_74_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_74_0", feature = "OVRPlugin+OVRP_1_74_0")]
    class OVRPlugin_OVRP_1_74_0: __il::Il2CppObject {
        methods {
            static fn ovrp_ChangeVirtualKeyboardTextContext(textContext: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_CreateVirtualKeyboard(createInfo: crate::GlobalNamespace::OVRPlugin_VirtualKeyboardCreateInfo) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_CreateVirtualKeyboardSpace(createInfo: crate::GlobalNamespace::OVRPlugin_VirtualKeyboardSpaceCreateInfo, keyboardSpace: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_DestroyVirtualKeyboard() -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetRenderModelProperties2(path: __il::Gc<__il::Il2CppString>, flags: crate::GlobalNamespace::OVRPlugin_RenderModelFlags, properties: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_RenderModelPropertiesInternal>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetSpaceUuid(space: __il::ByRef<u64>, uuid: __il::ByRefMut<crate::System::Guid>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetVirtualKeyboardScale(location: __il::ByRefMut<f32>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SendVirtualKeyboardInput(inputInfo: crate::GlobalNamespace::OVRPlugin_VirtualKeyboardInputInfo, interactorRootPose: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Posef>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SuggestVirtualKeyboardLocation(locationInfo: crate::GlobalNamespace::OVRPlugin_VirtualKeyboardLocationInfo) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_75_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_75_0", feature = "OVRPlugin+OVRP_1_75_0")]
    class OVRPlugin_OVRP_1_75_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_76_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_76_0", feature = "OVRPlugin+OVRP_1_76_0")]
    class OVRPlugin_OVRP_1_76_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetNodePoseStateAtTime(_cordl_time: f64, nodeId: crate::GlobalNamespace::OVRPlugin_Node, nodePoseState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_PoseStatef>) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_78_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_78_0", feature = "OVRPlugin+OVRP_1_78_0")]
    class OVRPlugin_OVRP_1_78_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetBodyState(stepId: crate::GlobalNamespace::OVRPlugin_Step, frameIndex: i32, bodyState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_BodyStateInternal>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetBodyTrackingEnabled(value: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetBodyTrackingSupported(value: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetControllerSampleRateHz(controller: crate::GlobalNamespace::OVRPlugin_Controller, sampleRateHz: __il::ByRefMut<f32>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetControllerState5(controllerMask: u32, controllerState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_ControllerState5>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetCurrentInteractionProfile(hand: crate::GlobalNamespace::OVRPlugin_Hand, interactionProfile: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_InteractionProfile>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetEyeGazesState(stepId: crate::GlobalNamespace::OVRPlugin_Step, frameIndex: i32, eyeGazesState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_EyeGazesStateInternal>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetEyeTrackingEnabled(eyeTrackingEnabled: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetEyeTrackingSupported(eyeTrackingSupported: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetFaceState(stepId: crate::GlobalNamespace::OVRPlugin_Step, frameIndex: i32, faceState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_FaceStateInternal>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetFaceTrackingEnabled(faceTrackingEnabled: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetFaceTrackingSupported(faceTrackingSupported: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetFoveationEyeTracked(isEyeTrackedFoveation: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetFoveationEyeTrackedSupported(foveationSupported: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetLocalDimming(localDimmingMode: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetLocalDimmingSupported(localDimmingSupported: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetPassthroughCapabilityFlags(capabilityFlags: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_PassthroughCapabilityFlags>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetControllerHapticsAmplitudeEnvelope(controllerMask: crate::GlobalNamespace::OVRPlugin_Controller, hapticsVibration: crate::GlobalNamespace::OVRPlugin_HapticsAmplitudeEnvelopeVibration) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetControllerHapticsPcm(controllerMask: crate::GlobalNamespace::OVRPlugin_Controller, hapticsVibration: crate::GlobalNamespace::OVRPlugin_HapticsPcmVibration) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetControllerLocalizedVibration(controllerMask: crate::GlobalNamespace::OVRPlugin_Controller, hapticsLocationMask: crate::GlobalNamespace::OVRPlugin_HapticsLocation, frequency: f32, amplitude: f32) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetFoveationEyeTracked(isEyeTrackedFoveation: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetLocalDimming(localDimmingMode: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_StartBodyTracking() -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_StartEyeTracking() -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_StartFaceTracking() -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_StopBodyTracking() -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_StopEyeTracking() -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_StopFaceTracking() -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_79_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_79_0", feature = "OVRPlugin+OVRP_1_79_0")]
    class OVRPlugin_OVRP_1_79_0: __il::Il2CppObject {
        methods {
            static fn ovrp_CreateSpaceUser(spaceUserId: __il::ByRef<u64>, spaceUserHandle: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_DeclareUser(userId: __il::ByRef<u64>, userHandle: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_DestroySpaceUser(userHandle: __il::ByRef<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetSpaceUserId(spaceUserHandle: __il::ByRef<u64>, spaceUserId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_LocateSpace2(location: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_SpaceLocationf>, space: __il::ByRef<u64>, trackingOrigin: crate::GlobalNamespace::OVRPlugin_TrackingOrigin) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SaveSpaceList(spaces: __il::Gc<__il::Il2CppObject>, numSpaces: u32, location: crate::GlobalNamespace::OVRPlugin_SpaceStorageLocation, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_ShareSpaces(spaces: __il::Gc<__il::Il2CppObject>, numSpaces: u32, userHandles: __il::Gc<__il::Il2CppObject>, numUsers: u32, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_7_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_7_0", feature = "OVRPlugin+OVRP_1_7_0")]
    class OVRPlugin_OVRP_1_7_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetAppChromaticCorrection() -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_SetAppChromaticCorrection(value: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_81_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_81_0", feature = "OVRPlugin+OVRP_1_81_0")]
    class OVRPlugin_OVRP_1_81_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_82_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_82_0", feature = "OVRPlugin+OVRP_1_82_0")]
    class OVRPlugin_OVRP_1_82_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetSpaceTriangleMesh(space: __il::ByRefMut<u64>, triangleMeshInternal: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_TriangleMeshInternal>) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_83_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_83_0", feature = "OVRPlugin+OVRP_1_83_0")]
    class OVRPlugin_OVRP_1_83_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetControllerState6(controllerMask: u32, controllerState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_ControllerState6>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetVirtualKeyboardDirtyTextures(textureIds: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_VirtualKeyboardTextureIdsInternal>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetVirtualKeyboardModelAnimationStates(animationStates: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_VirtualKeyboardModelAnimationStatesInternal>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetVirtualKeyboardTextureData(textureId: u64, textureData: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_VirtualKeyboardTextureData>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetVirtualKeyboardModelVisibility(visibility: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_VirtualKeyboardModelVisibility>) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_84_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_84_0", feature = "OVRPlugin+OVRP_1_84_0")]
    class OVRPlugin_OVRP_1_84_0: __il::Il2CppObject {
        methods {
            static fn ovrp_CreatePassthroughColorLut(channels: crate::GlobalNamespace::OVRPlugin_PassthroughColorLutChannels, resolution: u32, data: crate::GlobalNamespace::OVRPlugin_PassthroughColorLutData, colorLut: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_DestroyPassthroughColorLut(colorLut: u64) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetEyeLayerRecommendedResolution(recommendedDimensions: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Sizei>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetLayerRecommendedResolution(layerId: i32, recommendedDimensions: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Sizei>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_QplCreateMarkerHandle(name: __il::Gc<__il::Il2CppString>, nameHandle: __il::ByRefMut<i32>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_QplDestroyMarkerHandle(nameHandle: i32) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_QplMarkerAnnotation(markerId: i32, annotationKey: __il::Gc<__il::Il2CppString>, annotationValue: __il::Gc<__il::Il2CppString>, instanceKey: i32) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_QplMarkerEnd(markerId: i32, resultTypeId: crate::GlobalNamespace::OVRPlugin_Qpl_ResultType, instanceKey: i32, timestampMs: i64) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_QplMarkerPoint(markerId: i32, name: __il::Gc<__il::Il2CppString>, instanceKey: i32, timestampMs: i64) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_QplMarkerPointCached(markerId: i32, nameHandle: i32, instanceKey: i32, timestampMs: i64) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_QplMarkerStart(markerId: i32, instanceKey: i32, timestampMs: i64) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetInsightPassthroughStyle2(layerId: i32, style: __il::ByRef<crate::GlobalNamespace::OVRPlugin_InsightPassthroughStyle2>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_UpdatePassthroughColorLut(colorLut: u64, data: crate::GlobalNamespace::OVRPlugin_PassthroughColorLutData) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_85_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_85_0", feature = "OVRPlugin+OVRP_1_85_0")]
    class OVRPlugin_OVRP_1_85_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetPassthroughCapabilities(capabilityFlags: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_PassthroughCapabilities>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_OnEditorShutdown() -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_86_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_86_0", feature = "OVRPlugin+OVRP_1_86_0")]
    class OVRPlugin_OVRP_1_86_0: __il::Il2CppObject {
        methods {
            static fn ovrp_AreHandPosesGeneratedByControllerData(stepId: crate::GlobalNamespace::OVRPlugin_Step, nodeId: crate::GlobalNamespace::OVRPlugin_Node, isGeneratedByControllerData: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetControllerIsInHand(stepId: crate::GlobalNamespace::OVRPlugin_Step, nodeId: crate::GlobalNamespace::OVRPlugin_Node, isInHand: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetCurrentDetachedInteractionProfile(hand: crate::GlobalNamespace::OVRPlugin_Hand, interactionProfile: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_InteractionProfile>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_IsControllerDrivenHandPosesEnabled(enabled: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_IsMultimodalHandsControllersSupported(supported: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetControllerDrivenHandPoses(controllerDrivenHandPoses: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetMultimodalHandsControllersSupported(supported: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_87_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_87_0", feature = "OVRPlugin+OVRP_1_87_0")]
    class OVRPlugin_OVRP_1_87_0: __il::Il2CppObject {
        methods {
            static fn ovrp_AreControllerDrivenHandPosesNatural(natural: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetPassthroughPreferences(preferences: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_PassthroughPreferences>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetControllerDrivenHandPosesAreNatural(controllerDrivenHandPosesAreNatural: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetEyeBufferSharpenType(sharpenType: crate::GlobalNamespace::OVRPlugin_LayerSharpenType) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_88_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_88_0", feature = "OVRPlugin+OVRP_1_88_0")]
    class OVRPlugin_OVRP_1_88_0: __il::Il2CppObject {
        methods {
            static fn ovrp_SetSimultaneousHandsAndControllersEnabled(enabled: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_89_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_89_0", feature = "OVRPlugin+OVRP_1_89_0")]
    class OVRPlugin_OVRP_1_89_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_8_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_8_0", feature = "OVRPlugin+OVRP_1_8_0")]
    class OVRPlugin_OVRP_1_8_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetBoundaryConfigured() -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_GetBoundaryDimensions(boundaryType: crate::GlobalNamespace::OVRPlugin_BoundaryType) -> crate::GlobalNamespace::OVRPlugin_Vector3f;
            static fn ovrp_GetBoundaryGeometry(boundaryType: crate::GlobalNamespace::OVRPlugin_BoundaryType) -> crate::GlobalNamespace::OVRPlugin_BoundaryGeometry;
            static fn ovrp_GetBoundaryVisible() -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_GetNodeAcceleration2(stateId: i32, nodeId: crate::GlobalNamespace::OVRPlugin_Node) -> crate::GlobalNamespace::OVRPlugin_Posef;
            static fn ovrp_GetNodePose2(stateId: i32, nodeId: crate::GlobalNamespace::OVRPlugin_Node) -> crate::GlobalNamespace::OVRPlugin_Posef;
            static fn ovrp_GetNodeVelocity2(stateId: i32, nodeId: crate::GlobalNamespace::OVRPlugin_Node) -> crate::GlobalNamespace::OVRPlugin_Posef;
            static fn ovrp_SetBoundaryVisible(value: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_TestBoundaryNode(nodeId: crate::GlobalNamespace::OVRPlugin_Node, boundaryType: crate::GlobalNamespace::OVRPlugin_BoundaryType) -> crate::GlobalNamespace::OVRPlugin_BoundaryTestResult;
            static fn ovrp_TestBoundaryPoint(point: crate::GlobalNamespace::OVRPlugin_Vector3f, boundaryType: crate::GlobalNamespace::OVRPlugin_BoundaryType) -> crate::GlobalNamespace::OVRPlugin_BoundaryTestResult;
            static fn ovrp_Update2(stateId: i32, frameIndex: i32, predictionSeconds: f64) -> crate::GlobalNamespace::OVRPlugin_Bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_90_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_90_0", feature = "OVRPlugin+OVRP_1_90_0")]
    class OVRPlugin_OVRP_1_90_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_91_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_91_0", feature = "OVRPlugin+OVRP_1_91_0")]
    class OVRPlugin_OVRP_1_91_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_92_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_92_0", feature = "OVRPlugin+OVRP_1_92_0")]
    class OVRPlugin_OVRP_1_92_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetBodyState4(stepId: crate::GlobalNamespace::OVRPlugin_Step, frameIndex: i32, bodyState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_BodyState4Internal>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetFaceState2(stepId: crate::GlobalNamespace::OVRPlugin_Step, frameIndex: i32, faceState: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_FaceState2Internal>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetFaceTracking2Enabled(faceTracking2Enabled: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetFaceTracking2Supported(faceTracking2Enabled: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetSkeleton3(skeletonType: crate::GlobalNamespace::OVRPlugin_SkeletonType, skeleton: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Skeleton3Internal>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_QplSetConsent(consent: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_RequestBodyTrackingFidelity(fidelity: crate::GlobalNamespace::OVRPlugin_BodyTrackingFidelity2) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_ResetBodyTrackingCalibration() -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_StartBodyTracking2(jointSet: crate::GlobalNamespace::OVRPlugin_BodyJointSet) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_StartFaceTracking2(requestedDataSources: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_FaceTrackingDataSource>>, requestedDataSourcesCount: u32) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_StopFaceTracking2() -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SuggestBodyTrackingCalibrationOverride(calibrationInfo: crate::GlobalNamespace::OVRPlugin_BodyTrackingCalibrationInfo) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_93_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_93_0", feature = "OVRPlugin+OVRP_1_93_0")]
    class OVRPlugin_OVRP_1_93_0: __il::Il2CppObject {
        methods {
            static fn ovrp_IsSetWideMotionModeHandPosesEnabled(enabled: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetWideMotionModeHandPoses(wideMotionModeHandPoses: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_94_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_94_0", feature = "OVRPlugin+OVRP_1_94_0")]
    class OVRPlugin_OVRP_1_94_0: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_95_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_95_0", feature = "OVRPlugin+OVRP_1_95_0")]
    class OVRPlugin_OVRP_1_95_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetActionStateBoolean(path: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetActionStateFloat(path: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<f32>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_GetActionStatePose(path: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Posef>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetDeveloperTelemetryConsent(consent: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_96_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_96_0", feature = "OVRPlugin+OVRP_1_96_0")]
    class OVRPlugin_OVRP_1_96_0: __il::Il2CppObject {
        methods {
            static fn ovrp_QplMarkerAnnotationVariant(markerId: i32, annotationKey: __il::Gc<__il::Il2CppString>, annotationValue: __il::ByRef<crate::GlobalNamespace::OVRPlugin_Qpl_Variant>, instanceKey: i32) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_QplMarkerPointData(markerId: i32, name: __il::Gc<__il::Il2CppString>, annotations: __il::Gc<__il::Il2CppObject>, annotationCount: i32, instanceKey: i32, timestampMs: i64) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_97_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_97_0", feature = "OVRPlugin+OVRP_1_97_0")]
    class OVRPlugin_OVRP_1_97_0: __il::Il2CppObject {
        methods {
            static fn ovrp_DiscoverSpaces(info: __il::ByRef<crate::GlobalNamespace::OVRPlugin_SpaceDiscoveryInfo>, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_EraseSpaces(spaceCount: u32, spaces: __il::Gc<__il::Il2CppObject>, uuidCount: u32, uuids: __il::Gc<__il::Il2CppObject>, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_RetrieveSpaceDiscoveryResults(requestId: u64, results: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_SpaceDiscoveryResults>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SaveSpaces(spaceCount: u32, spaces: __il::Gc<__il::Il2CppObject>, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_98_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_98_0", feature = "OVRPlugin+OVRP_1_98_0")]
    class OVRPlugin_OVRP_1_98_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetBoundaryVisibility(boundaryVisibility: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_BoundaryVisibility>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_RequestBoundaryVisibility(boundaryVisibility: crate::GlobalNamespace::OVRPlugin_BoundaryVisibility) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_99_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_99_0", feature = "OVRPlugin+OVRP_1_99_0")]
    class OVRPlugin_OVRP_1_99_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetTrackingPoseEnabledForInvisibleSession(trackingPoseEnabled: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_Bool>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ovrp_SetTrackingPoseEnabledForInvisibleSession(trackingPoseEnabled: crate::GlobalNamespace::OVRPlugin_Bool) -> crate::GlobalNamespace::OVRPlugin_Result;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OVRP_1_9_0")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OVRP_1_9_0", feature = "OVRPlugin+OVRP_1_9_0")]
    class OVRPlugin_OVRP_1_9_0: __il::Il2CppObject {
        methods {
            static fn ovrp_GetActiveController() -> crate::GlobalNamespace::OVRPlugin_Controller;
            static fn ovrp_GetAppPerfStats() -> crate::GlobalNamespace::OVRPlugin_AppPerfStats;
            static fn ovrp_GetBoundaryGeometry2(boundaryType: crate::GlobalNamespace::OVRPlugin_BoundaryType, points: crate::System::IntPtr, pointsCount: __il::ByRefMut<i32>) -> crate::GlobalNamespace::OVRPlugin_Bool;
            static fn ovrp_GetConnectedControllers() -> crate::GlobalNamespace::OVRPlugin_Controller;
            static fn ovrp_GetSystemHeadsetType() -> crate::GlobalNamespace::OVRPlugin_SystemHeadset;
            static fn ovrp_ResetAppPerfStats() -> crate::GlobalNamespace::OVRPlugin_Bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OptionalBool")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OptionalBool")]
    enum OVRPlugin_OptionalBool: i32 {
        False = 0i32,
        True = 1i32,
        Unknown = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OverlayFlag")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OverlayFlag")]
    enum OVRPlugin_OverlayFlag: i32 {
        None = 0i32,
        OnTop = 1i32,
        HeadLocked = 2i32,
        NoDepth = 4i32,
        ExpensiveSuperSample = 8i32,
        EfficientSuperSample = 16i32,
        EfficientSharpen = 32i32,
        BicubicFiltering = 64i32,
        ExpensiveSharpen = 128i32,
        ShapeFlagRangeMask = 240i32,
        SecureContent = 256i32,
        Hidden = 512i32,
        AutoFiltering = 1024i32,
        PremultipliedAlpha = 1048576i32,
        ;
        ShapeFlag_Quad = None,
        ShapeFlag_Cylinder = EfficientSuperSample,
        ShapeFlag_Cubemap = EfficientSharpen,
        ShapeFlag_OffcenterCubemap = BicubicFiltering,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+OverlayShape")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/OverlayShape")]
    enum OVRPlugin_OverlayShape: i32 {
        Quad = 0i32,
        Cylinder = 1i32,
        Cubemap = 2i32,
        OffcenterCubemap = 4i32,
        Equirect = 5i32,
        ReconstructionPassthrough = 7i32,
        SurfaceProjectedPassthrough = 8i32,
        Fisheye = 9i32,
        KeyboardHandsPassthrough = 10i32,
        KeyboardMaskedHandsPassthrough = 11i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+PassthroughCapabilities")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/PassthroughCapabilities", feature = "OVRPlugin+PassthroughCapabilities")]
    struct OVRPlugin_PassthroughCapabilities {
        fields {
            pub Fields: crate::GlobalNamespace::OVRPlugin_PassthroughCapabilityFields,
            pub Flags: crate::GlobalNamespace::OVRPlugin_PassthroughCapabilityFlags,
            pub MaxColorLutResolution: u32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+PassthroughCapabilityFields")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/PassthroughCapabilityFields")]
    enum OVRPlugin_PassthroughCapabilityFields: i32 {
        Flags = 1i32,
        MaxColorLutResolution = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+PassthroughCapabilityFlags")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/PassthroughCapabilityFlags")]
    enum OVRPlugin_PassthroughCapabilityFlags: i32 {
        Passthrough = 1i32,
        Color = 2i32,
        Depth = 4i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+PassthroughColorLutChannels")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/PassthroughColorLutChannels")]
    enum OVRPlugin_PassthroughColorLutChannels: i32 {
        Rgb = 1i32,
        Rgba = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+PassthroughColorLutData")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/PassthroughColorLutData", feature = "OVRPlugin+PassthroughColorLutData")]
    struct OVRPlugin_PassthroughColorLutData {
        fields {
            pub BufferSize: u32,
            pub Buffer: crate::System::IntPtr,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+PassthroughPreferenceFields")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/PassthroughPreferenceFields")]
    enum OVRPlugin_PassthroughPreferenceFields: i32 {
        Flags = 1i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+PassthroughPreferenceFlags")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/PassthroughPreferenceFlags")]
    enum OVRPlugin_PassthroughPreferenceFlags: i64 {
        DefaultToActive = 1i64,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+PassthroughPreferences")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/PassthroughPreferences", feature = "OVRPlugin+PassthroughPreferences")]
    struct OVRPlugin_PassthroughPreferences {
        fields {
            pub Fields: crate::GlobalNamespace::OVRPlugin_PassthroughPreferenceFields,
            pub Flags: crate::GlobalNamespace::OVRPlugin_PassthroughPreferenceFlags,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+PerfMetrics")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/PerfMetrics")]
    enum OVRPlugin_PerfMetrics: i32 {
        App_CpuTime_Float = 0i32,
        App_GpuTime_Float = 1i32,
        Compositor_CpuTime_Float = 3i32,
        Compositor_GpuTime_Float = 4i32,
        Compositor_DroppedFrameCount_Int = 5i32,
        System_GpuUtilPercentage_Float = 7i32,
        System_CpuUtilAveragePercentage_Float = 8i32,
        System_CpuUtilWorstPercentage_Float = 9i32,
        Device_CpuClockFrequencyInMHz_Float = 10i32,
        Device_GpuClockFrequencyInMHz_Float = 11i32,
        Device_CpuClockLevel_Int = 12i32,
        Device_GpuClockLevel_Int = 13i32,
        Compositor_SpaceWarp_Mode_Int = 14i32,
        Device_CpuCore0UtilPercentage_Float = 32i32,
        Device_CpuCore1UtilPercentage_Float = 33i32,
        Device_CpuCore2UtilPercentage_Float = 34i32,
        Device_CpuCore3UtilPercentage_Float = 35i32,
        Device_CpuCore4UtilPercentage_Float = 36i32,
        Device_CpuCore5UtilPercentage_Float = 37i32,
        Device_CpuCore6UtilPercentage_Float = 38i32,
        Device_CpuCore7UtilPercentage_Float = 39i32,
        Count = 40i32,
        EnumSize = 2147483647i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+PinnedArray_1")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/PinnedArray`1", feature = "OVRPlugin+PinnedArray_1")]
    struct OVRPlugin_PinnedArray_1<T> {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _handle: crate::System::Runtime::InteropServices::GCHandle,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(array: __il::Gc<__il::Il2CppArray<T>>) = ".ctor";
            static fn op_Implicit(pinnedArray: crate::GlobalNamespace::OVRPlugin_PinnedArray_1<T>) -> crate::System::IntPtr;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+PlatformUI")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/PlatformUI")]
    enum OVRPlugin_PlatformUI: i32 {
        ConfirmQuit = 1i32,
        GlobalMenuTutorial = 2i32,
        None = -1i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+PolygonalBoundary2DInternal")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/PolygonalBoundary2DInternal", feature = "OVRPlugin+PolygonalBoundary2DInternal")]
    struct OVRPlugin_PolygonalBoundary2DInternal {
        fields {
            pub vertexCapacityInput: i32,
            pub vertexCountOutput: i32,
            pub vertices: crate::System::IntPtr,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+PoseStatef")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/PoseStatef", feature = "OVRPlugin+PoseStatef")]
    struct OVRPlugin_PoseStatef {
        fields {
            pub Pose: crate::GlobalNamespace::OVRPlugin_Posef,
            pub Velocity: crate::GlobalNamespace::OVRPlugin_Vector3f,
            pub Acceleration: crate::GlobalNamespace::OVRPlugin_Vector3f,
            pub AngularVelocity: crate::GlobalNamespace::OVRPlugin_Vector3f,
            pub AngularAcceleration: crate::GlobalNamespace::OVRPlugin_Vector3f,
            pub Time: f64,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Posef")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Posef", feature = "OVRPlugin+Posef")]
    struct OVRPlugin_Posef {
        fields {
            pub Orientation: crate::GlobalNamespace::OVRPlugin_Quatf,
            pub Position: crate::GlobalNamespace::OVRPlugin_Vector3f,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+ProcessorPerformanceLevel")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/ProcessorPerformanceLevel")]
    enum OVRPlugin_ProcessorPerformanceLevel: i32 {
        PowerSavings = 0i32,
        SustainedLow = 1i32,
        SustainedHigh = 2i32,
        Boost = 3i32,
        EnumSize = 2147483647i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Qpl")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Qpl", feature = "OVRPlugin+Qpl")]
    class OVRPlugin_Qpl: __il::Il2CppObject {
        consts {
            AutoSetTimeoutMs: i32 = 0i32;
            AutoSetTimestampMs: i64 = -1i64;
            DefaultInstanceKey: i32 = 0i32;
        }
        types {
            #[cfg(feature = "OVRPlugin+Qpl+Annotation")]
            pub Annotation = crate::GlobalNamespace::OVRPlugin_Qpl_Annotation;
            #[cfg(feature = "OVRPlugin+Qpl+ResultType")]
            pub ResultType = crate::GlobalNamespace::OVRPlugin_Qpl_ResultType;
            #[cfg(feature = "OVRPlugin+Qpl+Variant")]
            pub Variant = crate::GlobalNamespace::OVRPlugin_Qpl_Variant;
            #[cfg(feature = "OVRPlugin+Qpl+VariantType")]
            pub VariantType = crate::GlobalNamespace::OVRPlugin_Qpl_VariantType;
        }
        methods {
            static fn CreateMarkerHandle(name: __il::Gc<__il::Il2CppString>, nameHandle: __il::ByRefMut<i32>) -> bool;
            static fn DestroyMarkerHandle(nameHandle: i32) -> bool;
            static fn MarkerAnnotation_Il2CppString0(markerId: i32, annotationKey: __il::Gc<__il::Il2CppString>, annotationValue: __il::Gc<__il::Il2CppString>, instanceKey: i32) = "MarkerAnnotation";
            static fn MarkerAnnotation_OVRPlugin_Qpl_Variant1(markerId: i32, annotationKey: __il::Gc<__il::Il2CppString>, annotationValue: crate::GlobalNamespace::OVRPlugin_Qpl_Variant, instanceKey: i32) -> crate::GlobalNamespace::OVRPlugin_Result = "MarkerAnnotation";
            static fn MarkerEnd(markerId: i32, resultTypeId: crate::GlobalNamespace::OVRPlugin_Qpl_ResultType, instanceKey: i32, timestampMs: i64);
            static fn MarkerPointCached(markerId: i32, nameHandle: i32, instanceKey: i32, timestampMs: i64);
            static fn MarkerPoint_Il2CppObject_i32_i32_i64_1(markerId: i32, name: __il::Gc<__il::Il2CppString>, annotations: __il::Gc<__il::Il2CppObject>, annotationCount: i32, instanceKey: i32, timestampMs: i64) -> crate::GlobalNamespace::OVRPlugin_Result = "MarkerPoint";
            static fn MarkerPoint_i32_i64_0(markerId: i32, name: __il::Gc<__il::Il2CppString>, instanceKey: i32, timestampMs: i64) -> crate::GlobalNamespace::OVRPlugin_Result = "MarkerPoint";
            static fn MarkerStart(markerId: i32, instanceKey: i32, timestampMs: i64);
            static fn MarkerStartForJoin(markerId: i32, joinId: __il::Gc<__il::Il2CppString>, cancelMarkerIfAppBackgrounded: crate::GlobalNamespace::OVRPlugin_Bool, instanceKey: i32, timestampMs: i64);
            static fn SetConsent(consent: crate::GlobalNamespace::OVRPlugin_Bool);
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Qpl+Annotation")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Qpl/Annotation", feature = "OVRPlugin+Qpl+Annotation")]
    struct OVRPlugin_Qpl_Annotation {
        fields {
            pub Key: __il::Gc<__il::Il2CppObject>,
            pub Value: crate::GlobalNamespace::OVRPlugin_Qpl_Variant,
        }
        types {
            #[cfg(feature = "OVRPlugin+Qpl+Annotation+Builder")]
            pub Builder = crate::GlobalNamespace::OVRPlugin_Qpl_Annotation_Builder;
        }
        methods {
            inst fn _ctor(key: __il::Gc<__il::Il2CppObject>, value: crate::GlobalNamespace::OVRPlugin_Qpl_Variant) = ".ctor";
            inst fn get_KeyStr() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Qpl+Annotation+Builder")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Qpl/Annotation/Builder", feature = "OVRPlugin+Qpl+Annotation+Builder")]
    struct OVRPlugin_Qpl_Annotation_Builder {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _entries: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRPlugin_Qpl_Annotation_Builder_Entry>>,
            pub _ownedStrings: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::IntPtr>>,
        }
        types {
            #[cfg(feature = "OVRPlugin+Qpl+Annotation+Builder+Entry")]
            pub Entry = crate::GlobalNamespace::OVRPlugin_Qpl_Annotation_Builder_Entry;
        }
        methods {
            inst fn Add_Il2CppObject2(key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>) -> crate::GlobalNamespace::OVRPlugin_Qpl_Annotation_Builder = "Add";
            inst fn Add_Il2CppObject_i32_6(key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>, count: i32) -> crate::GlobalNamespace::OVRPlugin_Qpl_Annotation_Builder = "Add";
            inst fn Add_Il2CppObject_i32_7(key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>, count: i32) -> crate::GlobalNamespace::OVRPlugin_Qpl_Annotation_Builder = "Add";
            inst fn Add_Il2CppObject_i32_8(key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>, count: i32) -> crate::GlobalNamespace::OVRPlugin_Qpl_Annotation_Builder = "Add";
            inst fn Add_Il2CppObject_i32_9(key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>, count: i32) -> crate::GlobalNamespace::OVRPlugin_Qpl_Annotation_Builder = "Add";
            inst fn Add_Il2CppString1(key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::OVRPlugin_Qpl_Annotation_Builder = "Add";
            inst fn Add_OVRPlugin_Qpl_Variant0(key: __il::Gc<__il::Il2CppString>, value: crate::GlobalNamespace::OVRPlugin_Qpl_Variant) -> crate::GlobalNamespace::OVRPlugin_Qpl_Annotation_Builder = "Add";
            inst fn Add__cordl_bool5(key: __il::Gc<__il::Il2CppString>, value: bool) -> crate::GlobalNamespace::OVRPlugin_Qpl_Annotation_Builder = "Add";
            inst fn Add_f64_4(key: __il::Gc<__il::Il2CppString>, value: f64) -> crate::GlobalNamespace::OVRPlugin_Qpl_Annotation_Builder = "Add";
            inst fn Add_i64_3(key: __il::Gc<__il::Il2CppString>, value: i64) -> crate::GlobalNamespace::OVRPlugin_Qpl_Annotation_Builder = "Add";
            inst fn Copy(str: __il::Gc<__il::Il2CppString>) -> crate::System::IntPtr;
            static fn Create() -> crate::GlobalNamespace::OVRPlugin_Qpl_Annotation_Builder;
            inst fn Dispose();
            inst fn ToNativeArray(allocator: crate::Unity::Collections::Allocator) -> crate::Unity::Collections::NativeArray_1<crate::GlobalNamespace::OVRPlugin_Qpl_Annotation>;
            inst fn get_Count() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Qpl+Annotation+Builder+Entry")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Qpl/Annotation/Builder/Entry", feature = "OVRPlugin+Qpl+Annotation+Builder+Entry")]
    struct OVRPlugin_Qpl_Annotation_Builder_Entry {
        fields {
            pub Key: crate::System::IntPtr,
            pub Value: crate::GlobalNamespace::OVRPlugin_Qpl_Variant,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Qpl+ResultType")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Qpl/ResultType")]
    enum OVRPlugin_Qpl_ResultType: i16 {
        Success = 2i16,
        Fail = 3i16,
        Cancel = 4i16,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Qpl+Variant")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Qpl/Variant", feature = "OVRPlugin+Qpl+Variant")]
    struct OVRPlugin_Qpl_Variant, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<16, u64>,
        }
        accessors {
            safe fn Type, set_Type: crate::GlobalNamespace::OVRPlugin_Qpl_VariantType = 0x0;
            safe fn Count, set_Count: i32 = 0x4;
            unsafe fn StringValue, set_StringValue: __il::Gc<__il::Il2CppObject> = 0x8;
            safe fn LongValue, set_LongValue: i64 = 0x8;
            safe fn DoubleValue, set_DoubleValue: f64 = 0x8;
            unsafe fn BoolValue, set_BoolValue: crate::GlobalNamespace::OVRPlugin_Bool = 0x8;
            unsafe fn StringValues, set_StringValues: __il::Gc<__il::Il2CppObject> = 0x8;
            unsafe fn LongValues, set_LongValues: __il::Gc<__il::Il2CppObject> = 0x8;
            unsafe fn DoubleValues, set_DoubleValues: __il::Gc<__il::Il2CppObject> = 0x8;
            unsafe fn BoolValues, set_BoolValues: __il::Gc<__il::Il2CppObject> = 0x8;
        }
        methods {
            static fn From_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> crate::GlobalNamespace::OVRPlugin_Qpl_Variant = "From";
            static fn From_Il2CppObject_i32_4(values: __il::Gc<__il::Il2CppObject>, count: i32) -> crate::GlobalNamespace::OVRPlugin_Qpl_Variant = "From";
            static fn From_Il2CppObject_i32_5(values: __il::Gc<__il::Il2CppObject>, count: i32) -> crate::GlobalNamespace::OVRPlugin_Qpl_Variant = "From";
            static fn From_Il2CppObject_i32_6(values: __il::Gc<__il::Il2CppObject>, count: i32) -> crate::GlobalNamespace::OVRPlugin_Qpl_Variant = "From";
            static fn From_Il2CppObject_i32_7(values: __il::Gc<__il::Il2CppObject>, count: i32) -> crate::GlobalNamespace::OVRPlugin_Qpl_Variant = "From";
            static fn From__cordl_bool3(value: bool) -> crate::GlobalNamespace::OVRPlugin_Qpl_Variant = "From";
            static fn From_f64_2(value: f64) -> crate::GlobalNamespace::OVRPlugin_Qpl_Variant = "From";
            static fn From_i64_1(value: i64) -> crate::GlobalNamespace::OVRPlugin_Qpl_Variant = "From";
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Qpl+VariantType")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Qpl/VariantType")]
    enum OVRPlugin_Qpl_VariantType: i32 {
        None = 0i32,
        String = 1i32,
        Int = 2i32,
        Double = 3i32,
        Bool = 4i32,
        StringArray = 5i32,
        IntArray = 6i32,
        DoubleArray = 7i32,
        BoolArray = 8i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Quatf")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Quatf", feature = "OVRPlugin+Quatf")]
    struct OVRPlugin_Quatf {
        fields {
            pub x: f32,
            pub y: f32,
            pub z: f32,
            pub w: f32,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(x: f32, y: f32, z: f32, w: f32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+RecenterFlags")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/RecenterFlags")]
    enum OVRPlugin_RecenterFlags: i32 {
        Default = 0i32,
        IgnoreAll = -2147483648i32,
        Count = -2147483647i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Rectf")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Rectf", feature = "OVRPlugin+Rectf")]
    struct OVRPlugin_Rectf {
        fields {
            pub Pos: crate::GlobalNamespace::OVRPlugin_Vector2f,
            pub Size: crate::GlobalNamespace::OVRPlugin_Sizef,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+RectfPair")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/RectfPair", feature = "OVRPlugin+RectfPair")]
    struct OVRPlugin_RectfPair {
        fields {
            pub Rect0: crate::GlobalNamespace::OVRPlugin_Rectf,
            pub Rect1: crate::GlobalNamespace::OVRPlugin_Rectf,
        }
        methods {
            inst fn get_Item(i: i32) -> crate::GlobalNamespace::OVRPlugin_Rectf;
            inst fn set_Item(i: i32, value: crate::GlobalNamespace::OVRPlugin_Rectf);
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Recti")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Recti", feature = "OVRPlugin+Recti")]
    struct OVRPlugin_Recti {
        fields {
            pub Pos: crate::GlobalNamespace::OVRPlugin_Vector2i,
            pub Size: crate::GlobalNamespace::OVRPlugin_Sizei,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+RectiPair")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/RectiPair", feature = "OVRPlugin+RectiPair")]
    struct OVRPlugin_RectiPair {
        fields {
            pub Rect0: crate::GlobalNamespace::OVRPlugin_Recti,
            pub Rect1: crate::GlobalNamespace::OVRPlugin_Recti,
        }
        methods {
            inst fn get_Item(i: i32) -> crate::GlobalNamespace::OVRPlugin_Recti;
            inst fn set_Item(i: i32, value: crate::GlobalNamespace::OVRPlugin_Recti);
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+RenderModelFlags")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/RenderModelFlags")]
    enum OVRPlugin_RenderModelFlags: i32 {
        SupportsGltf20Subset1 = 1i32,
        SupportsGltf20Subset2 = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+RenderModelProperties")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/RenderModelProperties", feature = "OVRPlugin+RenderModelProperties")]
    struct OVRPlugin_RenderModelProperties {
        fields {
            pub ModelName: __il::Gc<__il::Il2CppString>,
            pub ModelKey: u64,
            pub VendorId: u32,
            pub ModelVersion: u32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+RenderModelPropertiesInternal")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/RenderModelPropertiesInternal", feature = "OVRPlugin+RenderModelPropertiesInternal")]
    struct OVRPlugin_RenderModelPropertiesInternal {
        fields {
            pub ModelName: __il::Gc<__il::Il2CppArray<u8>>,
            pub ModelKey: u64,
            pub VendorId: u32,
            pub ModelVersion: u32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Result")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Result")]
    enum OVRPlugin_Result: i32 {
        Success = 0i32,
        Success_EventUnavailable = 1i32,
        Success_Pending = 2i32,
        Success_ColocationSessionAlreadyAdvertising = 3001i32,
        Success_ColocationSessionAlreadyDiscovering = 3002i32,
        Warning_BoundaryVisibilitySuppressionNotAllowed = 9030i32,
        Failure_FutureInvalid = -10001i32,
        Failure_FuturePending = -10000i32,
        Failure_SpaceTooBright = -9006i32,
        Failure_SpaceTooDark = -9005i32,
        Failure_SpaceRateLimited = -9004i32,
        Failure_SpacePermissionInsufficient = -9003i32,
        Failure_SpaceInsufficientView = -9002i32,
        Failure_SpaceStorageAtCapacity = -9001i32,
        Failure_SpaceInsufficientResources = -9000i32,
        Failure_ColocationSessionNoDiscoveryMethodAvailable = -3003i32,
        Failure_ColocationSessionNetworkFailed = -3002i32,
        Failure_SpaceGroupNotFound = -2009i32,
        Failure_SpaceComponentStatusAlreadySet = -2008i32,
        Failure_SpaceComponentStatusPending = -2007i32,
        Failure_SpaceComponentNotEnabled = -2006i32,
        Failure_SpaceComponentNotSupported = -2005i32,
        Failure_SpaceNetworkRequestFailed = -2004i32,
        Failure_SpaceNetworkTimeout = -2003i32,
        Failure_SpaceLocalizationFailed = -2002i32,
        Failure_SpaceMappingInsufficient = -2001i32,
        Failure_SpaceCloudStorageDisabled = -2000i32,
        Failure_HandleInvalid = -1013i32,
        Failure_RuntimeUnavailable = -1012i32,
        Failure_ErrorInitializationFailed = -1011i32,
        Failure_ErrorLimitReached = -1010i32,
        Failure_DeprecatedOperation = -1009i32,
        Failure_DataIsInvalid = -1008i32,
        Failure_InsufficientSize = -1007i32,
        Failure_OperationFailed = -1006i32,
        Failure_NotYetImplemented = -1005i32,
        Failure_Unsupported = -1004i32,
        Failure_InvalidOperation = -1003i32,
        Failure_NotInitialized = -1002i32,
        Failure_InvalidParameter = -1001i32,
        Failure = -1000i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+RoomLayout")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/RoomLayout", feature = "OVRPlugin+RoomLayout")]
    struct OVRPlugin_RoomLayout {
        fields {
            pub floorUuid: crate::System::Guid,
            pub ceilingUuid: crate::System::Guid,
            pub wallUuids: __il::Gc<__il::Il2CppArray<crate::System::Guid>>,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+RoomLayoutInternal")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/RoomLayoutInternal", feature = "OVRPlugin+RoomLayoutInternal")]
    struct OVRPlugin_RoomLayoutInternal {
        fields {
            pub floorUuid: crate::System::Guid,
            pub ceilingUuid: crate::System::Guid,
            pub wallUuidCapacityInput: i32,
            pub wallUuidCountOutput: i32,
            pub wallUuids: crate::System::IntPtr,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SceneCaptureRequestInternal")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SceneCaptureRequestInternal", feature = "OVRPlugin+SceneCaptureRequestInternal")]
    struct OVRPlugin_SceneCaptureRequestInternal {
        fields {
            pub requestByteCount: i32,
            pub request: __il::Gc<__il::Il2CppString>,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+ShareSpacesGroupRecipientInfo")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/ShareSpacesGroupRecipientInfo", feature = "OVRPlugin+ShareSpacesGroupRecipientInfo")]
    struct OVRPlugin_ShareSpacesGroupRecipientInfo {
        fields {
            pub GroupCount: u32,
            pub GroupUuids: __il::Gc<__il::Il2CppObject>,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+ShareSpacesInfo")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/ShareSpacesInfo", feature = "OVRPlugin+ShareSpacesInfo")]
    struct OVRPlugin_ShareSpacesInfo {
        fields {
            pub RecipientType: crate::GlobalNamespace::OVRPlugin_ShareSpacesRecipientType,
            pub RecipientInfo: __il::Gc<__il::Il2CppObject>,
            pub SpaceCount: u32,
            pub Spaces: __il::Gc<__il::Il2CppObject>,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+ShareSpacesRecipientInfoBase")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/ShareSpacesRecipientInfoBase", feature = "OVRPlugin+ShareSpacesRecipientInfoBase")]
    struct OVRPlugin_ShareSpacesRecipientInfoBase, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+ShareSpacesRecipientType")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/ShareSpacesRecipientType")]
    enum OVRPlugin_ShareSpacesRecipientType: i32 {
        Group = 1i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Size3f")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Size3f", feature = "OVRPlugin+Size3f")]
    struct OVRPlugin_Size3f {
        fields {
            pub w: f32,
            pub h: f32,
            pub d: f32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Sizef")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Sizef", feature = "OVRPlugin+Sizef")]
    struct OVRPlugin_Sizef {
        fields {
            pub w: f32,
            pub h: f32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Sizei")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Sizei", feature = "OVRPlugin+Sizei")]
    struct OVRPlugin_Sizei {
        implements {
            crate::System::IEquatable_1<crate::GlobalNamespace::OVRPlugin_Sizei>,
        }
        fields {
            pub w: i32,
            pub h: i32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_OVRPlugin_Sizei0(other: crate::GlobalNamespace::OVRPlugin_Sizei) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Skeleton")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Skeleton", feature = "OVRPlugin+Skeleton")]
    struct OVRPlugin_Skeleton {
        fields {
            pub Type: crate::GlobalNamespace::OVRPlugin_SkeletonType,
            pub NumBones: u32,
            pub NumBoneCapsules: u32,
            pub Bones: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_Bone>>,
            pub BoneCapsules: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_BoneCapsule>>,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Skeleton2")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Skeleton2", feature = "OVRPlugin+Skeleton2")]
    struct OVRPlugin_Skeleton2 {
        fields {
            pub Type: crate::GlobalNamespace::OVRPlugin_SkeletonType,
            pub NumBones: u32,
            pub NumBoneCapsules: u32,
            pub Bones: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_Bone>>,
            pub BoneCapsules: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_BoneCapsule>>,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Skeleton2Internal")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Skeleton2Internal", feature = "OVRPlugin+Skeleton2Internal")]
    struct OVRPlugin_Skeleton2Internal {
        fields {
            pub Type: crate::GlobalNamespace::OVRPlugin_SkeletonType,
            pub NumBones: u32,
            pub NumBoneCapsules: u32,
            pub Bones_0: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_1: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_2: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_3: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_4: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_5: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_6: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_7: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_8: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_9: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_10: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_11: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_12: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_13: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_14: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_15: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_16: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_17: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_18: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_19: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_20: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_21: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_22: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_23: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_24: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_25: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_26: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_27: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_28: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_29: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_30: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_31: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_32: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_33: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_34: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_35: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_36: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_37: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_38: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_39: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_40: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_41: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_42: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_43: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_44: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_45: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_46: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_47: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_48: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_49: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_50: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_51: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_52: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_53: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_54: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_55: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_56: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_57: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_58: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_59: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_60: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_61: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_62: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_63: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_64: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_65: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_66: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_67: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_68: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_69: crate::GlobalNamespace::OVRPlugin_Bone,
            pub BoneCapsules_0: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_1: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_2: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_3: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_4: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_5: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_6: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_7: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_8: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_9: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_10: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_11: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_12: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_13: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_14: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_15: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_16: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_17: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_18: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Skeleton3Internal")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Skeleton3Internal", feature = "OVRPlugin+Skeleton3Internal")]
    struct OVRPlugin_Skeleton3Internal {
        fields {
            pub Type: crate::GlobalNamespace::OVRPlugin_SkeletonType,
            pub NumBones: u32,
            pub NumBoneCapsules: u32,
            pub Bones_0: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_1: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_2: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_3: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_4: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_5: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_6: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_7: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_8: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_9: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_10: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_11: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_12: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_13: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_14: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_15: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_16: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_17: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_18: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_19: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_20: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_21: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_22: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_23: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_24: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_25: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_26: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_27: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_28: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_29: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_30: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_31: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_32: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_33: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_34: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_35: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_36: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_37: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_38: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_39: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_40: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_41: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_42: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_43: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_44: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_45: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_46: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_47: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_48: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_49: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_50: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_51: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_52: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_53: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_54: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_55: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_56: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_57: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_58: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_59: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_60: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_61: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_62: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_63: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_64: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_65: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_66: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_67: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_68: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_69: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_70: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_71: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_72: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_73: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_74: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_75: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_76: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_77: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_78: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_79: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_80: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_81: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_82: crate::GlobalNamespace::OVRPlugin_Bone,
            pub Bones_83: crate::GlobalNamespace::OVRPlugin_Bone,
            pub BoneCapsules_0: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_1: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_2: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_3: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_4: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_5: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_6: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_7: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_8: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_9: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_10: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_11: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_12: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_13: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_14: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_15: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_16: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_17: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
            pub BoneCapsules_18: crate::GlobalNamespace::OVRPlugin_BoneCapsule,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SkeletonConstants")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SkeletonConstants")]
    enum OVRPlugin_SkeletonConstants: i32 {
        MaxBoneCapsules = 19i32,
        MaxHandBones = 24i32,
        MaxXRHandBones = 26i32,
        MaxBodyBones = 70i32,
        MaxBones = 84i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SkeletonType")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SkeletonType")]
    enum OVRPlugin_SkeletonType: i32 {
        HandLeft = 0i32,
        HandRight = 1i32,
        Body = 2i32,
        FullBody = 3i32,
        XRHandLeft = 4i32,
        XRHandRight = 5i32,
        None = -1i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SpaceComponentType")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SpaceComponentType")]
    enum OVRPlugin_SpaceComponentType: i32 {
        Locatable = 0i32,
        Storable = 1i32,
        Sharable = 2i32,
        Bounded2D = 3i32,
        Bounded3D = 4i32,
        SemanticLabels = 5i32,
        RoomLayout = 6i32,
        SpaceContainer = 7i32,
        TriangleMesh = 1000269000i32,
        DynamicObject = 1000288007i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SpaceContainerInternal")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SpaceContainerInternal", feature = "OVRPlugin+SpaceContainerInternal")]
    struct OVRPlugin_SpaceContainerInternal {
        fields {
            pub uuidCapacityInput: i32,
            pub uuidCountOutput: i32,
            pub uuids: crate::System::IntPtr,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SpaceDiscoveryFilterInfoComponents")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SpaceDiscoveryFilterInfoComponents", feature = "OVRPlugin+SpaceDiscoveryFilterInfoComponents")]
    struct OVRPlugin_SpaceDiscoveryFilterInfoComponents {
        fields {
            pub Type: crate::GlobalNamespace::OVRPlugin_SpaceDiscoveryFilterType,
            pub Component: crate::GlobalNamespace::OVRPlugin_SpaceComponentType,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SpaceDiscoveryFilterInfoHeader")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SpaceDiscoveryFilterInfoHeader", feature = "OVRPlugin+SpaceDiscoveryFilterInfoHeader")]
    struct OVRPlugin_SpaceDiscoveryFilterInfoHeader {
        fields {
            pub Type: crate::GlobalNamespace::OVRPlugin_SpaceDiscoveryFilterType,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SpaceDiscoveryFilterInfoIds")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SpaceDiscoveryFilterInfoIds", feature = "OVRPlugin+SpaceDiscoveryFilterInfoIds")]
    struct OVRPlugin_SpaceDiscoveryFilterInfoIds {
        fields {
            pub Type: crate::GlobalNamespace::OVRPlugin_SpaceDiscoveryFilterType,
            pub NumIds: i32,
            pub Ids: __il::Gc<__il::Il2CppObject>,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SpaceDiscoveryFilterType")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SpaceDiscoveryFilterType")]
    enum OVRPlugin_SpaceDiscoveryFilterType: i32 {
        None = 0i32,
        Ids = 2i32,
        Component = 3i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SpaceDiscoveryInfo")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SpaceDiscoveryInfo", feature = "OVRPlugin+SpaceDiscoveryInfo")]
    struct OVRPlugin_SpaceDiscoveryInfo {
        fields {
            pub NumFilters: u32,
            pub Filters: __il::Gc<__il::Il2CppObject>,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SpaceDiscoveryResult")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SpaceDiscoveryResult", feature = "OVRPlugin+SpaceDiscoveryResult")]
    struct OVRPlugin_SpaceDiscoveryResult {
        fields {
            pub Space: u64,
            pub Uuid: crate::System::Guid,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SpaceDiscoveryResults")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SpaceDiscoveryResults", feature = "OVRPlugin+SpaceDiscoveryResults")]
    struct OVRPlugin_SpaceDiscoveryResults {
        fields {
            pub ResultCapacityInput: u32,
            pub ResultCountOutput: u32,
            pub Results: __il::Gc<__il::Il2CppObject>,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SpaceFilterInfoComponents")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SpaceFilterInfoComponents", feature = "OVRPlugin+SpaceFilterInfoComponents")]
    struct OVRPlugin_SpaceFilterInfoComponents {
        fields {
            pub Components: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_SpaceComponentType>>,
            pub NumComponents: i32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SpaceFilterInfoIds")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SpaceFilterInfoIds", feature = "OVRPlugin+SpaceFilterInfoIds")]
    struct OVRPlugin_SpaceFilterInfoIds {
        fields {
            pub Ids: __il::Gc<__il::Il2CppArray<crate::System::Guid>>,
            pub NumIds: i32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SpaceFlags")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SpaceFlags")]
    enum OVRPlugin_SpaceFlags: i32 {
        None = 0i32,
        AllowRecentering = 1i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SpaceLocationFlags")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SpaceLocationFlags")]
    enum OVRPlugin_SpaceLocationFlags: u64 {
        OrientationValid = 1u64,
        PositionValid = 2u64,
        OrientationTracked = 4u64,
        PositionTracked = 8u64,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SpaceLocationf")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SpaceLocationf", feature = "OVRPlugin+SpaceLocationf")]
    struct OVRPlugin_SpaceLocationf {
        fields {
            pub locationFlags: crate::GlobalNamespace::OVRPlugin_SpaceLocationFlags,
            pub pose: crate::GlobalNamespace::OVRPlugin_Posef,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SpaceQueryActionType")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SpaceQueryActionType")]
    enum OVRPlugin_SpaceQueryActionType: i32 {
        Load = 0i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SpaceQueryFilterType")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SpaceQueryFilterType")]
    enum OVRPlugin_SpaceQueryFilterType: i32 {
        None = 0i32,
        Ids = 1i32,
        Components = 2i32,
        Group = 3i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SpaceQueryInfo")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SpaceQueryInfo", feature = "OVRPlugin+SpaceQueryInfo")]
    struct OVRPlugin_SpaceQueryInfo {
        fields {
            pub QueryType: crate::GlobalNamespace::OVRPlugin_SpaceQueryType,
            pub MaxQuerySpaces: i32,
            pub Timeout: f64,
            pub Location: crate::GlobalNamespace::OVRPlugin_SpaceStorageLocation,
            pub ActionType: crate::GlobalNamespace::OVRPlugin_SpaceQueryActionType,
            pub FilterType: crate::GlobalNamespace::OVRPlugin_SpaceQueryFilterType,
            pub IdInfo: crate::GlobalNamespace::OVRPlugin_SpaceFilterInfoIds,
            pub ComponentsInfo: crate::GlobalNamespace::OVRPlugin_SpaceFilterInfoComponents,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SpaceQueryInfo2")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SpaceQueryInfo2", feature = "OVRPlugin+SpaceQueryInfo2")]
    struct OVRPlugin_SpaceQueryInfo2 {
        fields {
            pub QueryType: crate::GlobalNamespace::OVRPlugin_SpaceQueryType,
            pub MaxQuerySpaces: i32,
            pub Timeout: f64,
            pub Location: crate::GlobalNamespace::OVRPlugin_SpaceStorageLocation,
            pub ActionType: crate::GlobalNamespace::OVRPlugin_SpaceQueryActionType,
            pub FilterType: crate::GlobalNamespace::OVRPlugin_SpaceQueryFilterType,
            pub IdInfo: crate::GlobalNamespace::OVRPlugin_SpaceFilterInfoIds,
            pub ComponentsInfo: crate::GlobalNamespace::OVRPlugin_SpaceFilterInfoComponents,
            pub GroupUuidInfo: crate::System::Guid,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SpaceQueryResult")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SpaceQueryResult", feature = "OVRPlugin+SpaceQueryResult")]
    struct OVRPlugin_SpaceQueryResult {
        fields {
            pub space: u64,
            pub uuid: crate::System::Guid,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SpaceQueryType")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SpaceQueryType")]
    enum OVRPlugin_SpaceQueryType: i32 {
        Action = 0i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SpaceSemanticLabelInternal")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SpaceSemanticLabelInternal", feature = "OVRPlugin+SpaceSemanticLabelInternal")]
    struct OVRPlugin_SpaceSemanticLabelInternal {
        fields {
            pub byteCapacityInput: i32,
            pub byteCountOutput: i32,
            pub labels: crate::System::IntPtr,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SpaceStorageLocation")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SpaceStorageLocation")]
    enum OVRPlugin_SpaceStorageLocation: i32 {
        Invalid = 0i32,
        Local = 1i32,
        Cloud = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SpaceStoragePersistenceMode")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SpaceStoragePersistenceMode")]
    enum OVRPlugin_SpaceStoragePersistenceMode: i32 {
        Invalid = 0i32,
        Indefinite = 1i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SpatialAnchorCreateInfo")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SpatialAnchorCreateInfo", feature = "OVRPlugin+SpatialAnchorCreateInfo")]
    struct OVRPlugin_SpatialAnchorCreateInfo {
        fields {
            pub BaseTracking: crate::GlobalNamespace::OVRPlugin_TrackingOrigin,
            pub PoseInSpace: crate::GlobalNamespace::OVRPlugin_Posef,
            pub Time: f64,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Step")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Step")]
    enum OVRPlugin_Step: i32 {
        Physics = 0i32,
        Render = -1i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SystemHeadset")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SystemHeadset")]
    enum OVRPlugin_SystemHeadset: i32 {
        None = 0i32,
        Oculus_Quest = 8i32,
        Oculus_Quest_2 = 9i32,
        Meta_Quest_Pro = 10i32,
        Meta_Quest_3 = 11i32,
        Meta_Quest_3S = 12i32,
        Placeholder_13 = 13i32,
        Placeholder_14 = 14i32,
        Placeholder_15 = 15i32,
        Placeholder_16 = 16i32,
        Placeholder_17 = 17i32,
        Placeholder_18 = 18i32,
        Placeholder_19 = 19i32,
        Placeholder_20 = 20i32,
        Rift_DK1 = 4096i32,
        Rift_DK2 = 4097i32,
        Rift_CV1 = 4098i32,
        Rift_CB = 4099i32,
        Rift_S = 4100i32,
        Oculus_Link_Quest = 4101i32,
        Oculus_Link_Quest_2 = 4102i32,
        Meta_Link_Quest_Pro = 4103i32,
        Meta_Link_Quest_3 = 4104i32,
        Meta_Link_Quest_3S = 4105i32,
        PC_Placeholder_4106 = 4106i32,
        PC_Placeholder_4107 = 4107i32,
        PC_Placeholder_4108 = 4108i32,
        PC_Placeholder_4109 = 4109i32,
        PC_Placeholder_4110 = 4110i32,
        PC_Placeholder_4111 = 4111i32,
        PC_Placeholder_4112 = 4112i32,
        PC_Placeholder_4113 = 4113i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+SystemRegion")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/SystemRegion")]
    enum OVRPlugin_SystemRegion: i32 {
        Unspecified = 0i32,
        Japan = 1i32,
        China = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+TextureRectMatrixf")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/TextureRectMatrixf", feature = "OVRPlugin+TextureRectMatrixf")]
    struct OVRPlugin_TextureRectMatrixf {
        fields {
            pub leftRect: crate::UnityEngine::Rect,
            pub rightRect: crate::UnityEngine::Rect,
            pub leftScaleBias: crate::UnityEngine::Vector4,
            pub rightScaleBias: crate::UnityEngine::Vector4,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+TiledMultiResLevel")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/TiledMultiResLevel")]
    enum OVRPlugin_TiledMultiResLevel: i32 {
        Off = 0i32,
        LMSLow = 1i32,
        LMSMedium = 2i32,
        LMSHigh = 3i32,
        LMSHighTop = 4i32,
        EnumSize = 2147483647i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+TrackedKeyboardFlags")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/TrackedKeyboardFlags")]
    enum OVRPlugin_TrackedKeyboardFlags: i32 {
        Exists = 1i32,
        Local = 2i32,
        Remote = 4i32,
        Connected = 8i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+TrackedKeyboardPresentationStyles")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/TrackedKeyboardPresentationStyles")]
    enum OVRPlugin_TrackedKeyboardPresentationStyles: i32 {
        Unknown = 0i32,
        Opaque = 1i32,
        MR = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+TrackedKeyboardQueryFlags")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/TrackedKeyboardQueryFlags")]
    enum OVRPlugin_TrackedKeyboardQueryFlags: i32 {
        Local = 2i32,
        Remote = 4i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Tracker")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Tracker")]
    enum OVRPlugin_Tracker: i32 {
        Zero = 0i32,
        One = 1i32,
        Two = 2i32,
        Three = 3i32,
        Count = 4i32,
        None = -1i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+TrackingConfidence")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/TrackingConfidence")]
    enum OVRPlugin_TrackingConfidence: i32 {
        Low = 0i32,
        High = 1065353216i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+TrackingOrigin")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/TrackingOrigin")]
    enum OVRPlugin_TrackingOrigin: i32 {
        EyeLevel = 0i32,
        FloorLevel = 1i32,
        Stage = 2i32,
        View = 4i32,
        Count = 5i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+TriangleMeshInternal")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/TriangleMeshInternal", feature = "OVRPlugin+TriangleMeshInternal")]
    struct OVRPlugin_TriangleMeshInternal {
        fields {
            pub vertexCapacityInput: i32,
            pub vertexCountOutput: i32,
            pub vertices: crate::System::IntPtr,
            pub indexCapacityInput: i32,
            pub indexCountOutput: i32,
            pub indices: crate::System::IntPtr,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+UnifiedConsent")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/UnifiedConsent", feature = "OVRPlugin+UnifiedConsent")]
    class OVRPlugin_UnifiedConsent: __il::Il2CppObject {
        consts {
            ToolId: i32 = 1i32;
        }
        methods {
            static fn GetConsentMarkdownText() -> __il::Gc<__il::Il2CppString>;
            static fn GetConsentNotificationMarkdownText() -> __il::Gc<__il::Il2CppString>;
            static fn GetConsentSettingsChangeText() -> __il::Gc<__il::Il2CppString>;
            static fn GetConsentTitle() -> __il::Gc<__il::Il2CppString>;
            static fn GetUnifiedConsent() -> crate::System::Nullable_1<bool>;
            static fn IsConsentSettingsChangeEnabled() -> bool;
            static fn SaveUnifiedConsent(consentValue: bool) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn SaveUnifiedConsentWithOlderVersion(consentValue: bool, consentVersion: i32) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn SetNotificationShown() -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn ShouldShowTelemetryConsentWindow() -> bool;
            static fn ShouldShowTelemetryNotification() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+UnityOpenXR")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/UnityOpenXR", feature = "OVRPlugin+UnityOpenXR")]
    class OVRPlugin_UnityOpenXR: __il::Il2CppObject {
        methods {
            static fn HookGetInstanceProcAddr(func: crate::System::IntPtr) -> crate::System::IntPtr;
            ctor fn New();
            static fn OnAppSpaceChange(xrSpace: u64);
            static fn OnAppSpaceChange2(xrSpace: u64, spaceFlags: i32);
            static fn OnInstanceCreate(xrInstance: u64) -> bool;
            static fn OnInstanceDestroy(xrInstance: u64);
            static fn OnSessionBegin(xrSession: u64);
            static fn OnSessionCreate(xrSession: u64);
            static fn OnSessionDestroy(xrSession: u64);
            static fn OnSessionEnd(xrSession: u64);
            static fn OnSessionExiting(xrSession: u64);
            static fn OnSessionStateChange(oldState: i32, newState: i32);
            static fn SetClientVersion();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Vector2f")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Vector2f", feature = "OVRPlugin+Vector2f")]
    struct OVRPlugin_Vector2f {
        fields {
            pub x: f32,
            pub y: f32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Vector2i")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Vector2i", feature = "OVRPlugin+Vector2i")]
    struct OVRPlugin_Vector2i {
        fields {
            pub x: i32,
            pub y: i32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Vector3f")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Vector3f", feature = "OVRPlugin+Vector3f")]
    struct OVRPlugin_Vector3f {
        fields {
            pub x: f32,
            pub y: f32,
            pub z: f32,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Vector4f")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Vector4f", feature = "OVRPlugin+Vector4f")]
    struct OVRPlugin_Vector4f {
        fields {
            pub x: f32,
            pub y: f32,
            pub z: f32,
            pub w: f32,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+Vector4s")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/Vector4s", feature = "OVRPlugin+Vector4s")]
    struct OVRPlugin_Vector4s {
        fields {
            pub x: i16,
            pub y: i16,
            pub z: i16,
            pub w: i16,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+VirtualKeyboardCreateInfo")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/VirtualKeyboardCreateInfo", feature = "OVRPlugin+VirtualKeyboardCreateInfo")]
    struct OVRPlugin_VirtualKeyboardCreateInfo, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+VirtualKeyboardInputInfo")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/VirtualKeyboardInputInfo", feature = "OVRPlugin+VirtualKeyboardInputInfo")]
    struct OVRPlugin_VirtualKeyboardInputInfo {
        fields {
            pub inputSource: crate::GlobalNamespace::OVRPlugin_VirtualKeyboardInputSource,
            pub inputPose: crate::GlobalNamespace::OVRPlugin_Posef,
            pub inputState: crate::GlobalNamespace::OVRPlugin_VirtualKeyboardInputStateFlags,
            pub inputTrackingOriginType: crate::GlobalNamespace::OVRPlugin_TrackingOrigin,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+VirtualKeyboardInputSource")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/VirtualKeyboardInputSource")]
    enum OVRPlugin_VirtualKeyboardInputSource: i32 {
        Invalid = 0i32,
        ControllerRayLeft = 1i32,
        ControllerRayRight = 2i32,
        HandRayLeft = 3i32,
        HandRayRight = 4i32,
        ControllerDirectLeft = 5i32,
        ControllerDirectRight = 6i32,
        HandDirectIndexTipLeft = 7i32,
        HandDirectIndexTipRight = 8i32,
        EnumSize = 2147483647i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+VirtualKeyboardInputStateFlags")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/VirtualKeyboardInputStateFlags")]
    enum OVRPlugin_VirtualKeyboardInputStateFlags: u64 {
        IsPressed = 1u64,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+VirtualKeyboardLocationInfo")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/VirtualKeyboardLocationInfo", feature = "OVRPlugin+VirtualKeyboardLocationInfo")]
    struct OVRPlugin_VirtualKeyboardLocationInfo {
        fields {
            pub locationType: crate::GlobalNamespace::OVRPlugin_VirtualKeyboardLocationType,
            pub pose: crate::GlobalNamespace::OVRPlugin_Posef,
            pub scale: f32,
            pub trackingOriginType: crate::GlobalNamespace::OVRPlugin_TrackingOrigin,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+VirtualKeyboardLocationType")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/VirtualKeyboardLocationType")]
    enum OVRPlugin_VirtualKeyboardLocationType: i32 {
        Custom = 0i32,
        Far = 1i32,
        Direct = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+VirtualKeyboardModelAnimationState")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/VirtualKeyboardModelAnimationState", feature = "OVRPlugin+VirtualKeyboardModelAnimationState")]
    struct OVRPlugin_VirtualKeyboardModelAnimationState {
        fields {
            pub AnimationIndex: i32,
            pub Fraction: f32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+VirtualKeyboardModelAnimationStateBufferProvider")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/VirtualKeyboardModelAnimationStateBufferProvider", feature = "OVRPlugin+VirtualKeyboardModelAnimationStateBufferProvider")]
    class OVRPlugin_VirtualKeyboardModelAnimationStateBufferProvider: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(minimumBufferLength: i32, stateCount: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::System::IntPtr;
            virtual(13) fn Invoke(minimumBufferLength: i32, stateCount: i32) -> crate::System::IntPtr;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+VirtualKeyboardModelAnimationStateHandler")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/VirtualKeyboardModelAnimationStateHandler", feature = "OVRPlugin+VirtualKeyboardModelAnimationStateHandler")]
    class OVRPlugin_VirtualKeyboardModelAnimationStateHandler: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(state: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_VirtualKeyboardModelAnimationState>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(state: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_VirtualKeyboardModelAnimationState>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(state: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_VirtualKeyboardModelAnimationState>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+VirtualKeyboardModelAnimationStates")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/VirtualKeyboardModelAnimationStates", feature = "OVRPlugin+VirtualKeyboardModelAnimationStates")]
    struct OVRPlugin_VirtualKeyboardModelAnimationStates {
        fields {
            pub States: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_VirtualKeyboardModelAnimationState>>,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+VirtualKeyboardModelAnimationStatesInternal")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/VirtualKeyboardModelAnimationStatesInternal", feature = "OVRPlugin+VirtualKeyboardModelAnimationStatesInternal")]
    struct OVRPlugin_VirtualKeyboardModelAnimationStatesInternal {
        fields {
            pub StateCapacityInput: u32,
            pub StateCountOutput: u32,
            pub StatesBuffer: crate::System::IntPtr,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+VirtualKeyboardModelVisibility")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/VirtualKeyboardModelVisibility", feature = "OVRPlugin+VirtualKeyboardModelVisibility")]
    struct OVRPlugin_VirtualKeyboardModelVisibility {
        fields {
            pub _visible: crate::GlobalNamespace::OVRPlugin_Bool,
        }
        methods {
            inst fn get_Visible() -> bool;
            inst fn set_Visible(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+VirtualKeyboardSpaceCreateInfo")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/VirtualKeyboardSpaceCreateInfo", feature = "OVRPlugin+VirtualKeyboardSpaceCreateInfo")]
    struct OVRPlugin_VirtualKeyboardSpaceCreateInfo {
        fields {
            pub locationType: crate::GlobalNamespace::OVRPlugin_VirtualKeyboardLocationType,
            pub pose: crate::GlobalNamespace::OVRPlugin_Posef,
            pub trackingOriginType: crate::GlobalNamespace::OVRPlugin_TrackingOrigin,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+VirtualKeyboardTextureData")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/VirtualKeyboardTextureData", feature = "OVRPlugin+VirtualKeyboardTextureData")]
    struct OVRPlugin_VirtualKeyboardTextureData {
        fields {
            pub TextureWidth: u32,
            pub TextureHeight: u32,
            pub BufferCapacityInput: u32,
            pub BufferCountOutput: u32,
            pub Buffer: crate::System::IntPtr,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+VirtualKeyboardTextureIds")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/VirtualKeyboardTextureIds", feature = "OVRPlugin+VirtualKeyboardTextureIds")]
    struct OVRPlugin_VirtualKeyboardTextureIds {
        fields {
            pub TextureIds: __il::Gc<__il::Il2CppArray<u64>>,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+VirtualKeyboardTextureIdsInternal")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/VirtualKeyboardTextureIdsInternal", feature = "OVRPlugin+VirtualKeyboardTextureIdsInternal")]
    struct OVRPlugin_VirtualKeyboardTextureIdsInternal {
        fields {
            pub TextureIdCapacityInput: u32,
            pub TextureIdCountOutput: u32,
            pub TextureIdsBuffer: crate::System::IntPtr,
        }
    }
}
#[cfg(feature = "cordl_class_OVRPlugin+XrApi")]
cordl_type! {
    #[il2cpp("", "OVRPlugin/XrApi")]
    enum OVRPlugin_XrApi: i32 {
        Unknown = 0i32,
        CAPI = 1i32,
        VRAPI = 2i32,
        OpenXR = 3i32,
        EnumSize = 2147483647i32,
    }
}
