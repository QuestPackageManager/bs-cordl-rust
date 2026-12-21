use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+OpenVR")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "OpenVR", feature = "OVR+OpenVR+OpenVR")]
    class OpenVR: __il::Il2CppObject {
        consts {
            FnTable_Prefix: &'static str = "FnTable:";
            IVRApplications_Version: &'static str = "IVRApplications_006";
            IVRChaperoneSetup_Version: &'static str = "IVRChaperoneSetup_005";
            IVRChaperone_Version: &'static str = "IVRChaperone_003";
            IVRCompositor_Version: &'static str = "IVRCompositor_022";
            IVRDriverManager_Version: &'static str = "IVRDriverManager_001";
            IVRExtendedDisplay_Version: &'static str = "IVRExtendedDisplay_001";
            IVRIOBuffer_Version: &'static str = "IVRIOBuffer_001";
            IVRInput_Version: &'static str = "IVRInput_004";
            IVRNotifications_Version: &'static str = "IVRNotifications_002";
            IVROverlay_Version: &'static str = "IVROverlay_018";
            IVRRenderModels_Version: &'static str = "IVRRenderModels_006";
            IVRResources_Version: &'static str = "IVRResources_001";
            IVRScreenshots_Version: &'static str = "IVRScreenshots_001";
            IVRSettings_Version: &'static str = "IVRSettings_002";
            IVRSpatialAnchors_Version: &'static str = "IVRSpatialAnchors_001";
            IVRSystem_Version: &'static str = "IVRSystem_019";
            IVRTrackedCamera_Version: &'static str = "IVRTrackedCamera_003";
            k_nDriverNone: u32 = 4294967295u32;
            k_pch_App_ActionManifestURL_String: &'static str = "ActionManifestURL";
            k_pch_App_BindingAutosaveURLSuffix_String: &'static str = "AutosaveURL";
            k_pch_App_BindingCurrentURLSuffix_String: &'static str = "CurrentURL";
            k_pch_App_NeedToUpdateAutosaveSuffix_Bool: &'static str = "NeedToUpdateAutosave";
            k_pch_Camera_BoundsColorGammaA_Int32: &'static str = "cameraBoundsColorGammaA";
            k_pch_Camera_BoundsColorGammaB_Int32: &'static str = "cameraBoundsColorGammaB";
            k_pch_Camera_BoundsColorGammaG_Int32: &'static str = "cameraBoundsColorGammaG";
            k_pch_Camera_BoundsColorGammaR_Int32: &'static str = "cameraBoundsColorGammaR";
            k_pch_Camera_BoundsStrength_Int32: &'static str = "cameraBoundsStrength";
            k_pch_Camera_EnableCameraForCollisionBounds_Bool: &'static str = "enableCameraForCollisionBounds";
            k_pch_Camera_EnableCameraForRoomView_Bool: &'static str = "enableCameraForRoomView";
            k_pch_Camera_EnableCameraInDashboard_Bool: &'static str = "enableCameraInDashboard";
            k_pch_Camera_EnableCamera_Bool: &'static str = "enableCamera";
            k_pch_Camera_RoomViewMode_Int32: &'static str = "cameraRoomViewMode";
            k_pch_Camera_Section: &'static str = "camera";
            k_pch_CollisionBounds_CenterMarkerOn_Bool: &'static str = "CollisionBoundsCenterMarkerOn";
            k_pch_CollisionBounds_ColorGammaA_Int32: &'static str = "CollisionBoundsColorGammaA";
            k_pch_CollisionBounds_ColorGammaB_Int32: &'static str = "CollisionBoundsColorGammaB";
            k_pch_CollisionBounds_ColorGammaG_Int32: &'static str = "CollisionBoundsColorGammaG";
            k_pch_CollisionBounds_ColorGammaR_Int32: &'static str = "CollisionBoundsColorGammaR";
            k_pch_CollisionBounds_FadeDistance_Float: &'static str = "CollisionBoundsFadeDistance";
            k_pch_CollisionBounds_GroundPerimeterOn_Bool: &'static str = "CollisionBoundsGroundPerimeterOn";
            k_pch_CollisionBounds_PlaySpaceOn_Bool: &'static str = "CollisionBoundsPlaySpaceOn";
            k_pch_CollisionBounds_Section: &'static str = "collisionBounds";
            k_pch_CollisionBounds_Style_Int32: &'static str = "CollisionBoundsStyle";
            k_pch_Controller_Component_Base: &'static str = "base";
            k_pch_Controller_Component_GDC2015: &'static str = "gdc2015";
            k_pch_Controller_Component_HandGrip: &'static str = "handgrip";
            k_pch_Controller_Component_Status: &'static str = "status";
            k_pch_Controller_Component_Tip: &'static str = "tip";
            k_pch_Dashboard_ArcadeMode_Bool: &'static str = "arcadeMode";
            k_pch_Dashboard_EnableDashboard_Bool: &'static str = "enableDashboard";
            k_pch_Dashboard_EnableWebUI: &'static str = "webUI";
            k_pch_Dashboard_EnableWebUIDashboardReplacement: &'static str = "webUIDashboard";
            k_pch_Dashboard_EnableWebUIDevTools: &'static str = "webUIDevTools";
            k_pch_Dashboard_Section: &'static str = "dashboard";
            k_pch_Driver_Enable_Bool: &'static str = "enable";
            k_pch_Keyboard_OffsetLeftX: &'static str = "OffsetLeftX";
            k_pch_Keyboard_OffsetRightX: &'static str = "OffsetRightX";
            k_pch_Keyboard_OffsetY: &'static str = "OffsetY";
            k_pch_Keyboard_ScaleX: &'static str = "ScaleX";
            k_pch_Keyboard_ScaleY: &'static str = "ScaleY";
            k_pch_Keyboard_Section: &'static str = "keyboard";
            k_pch_Keyboard_Smoothing: &'static str = "Smoothing";
            k_pch_Keyboard_TutorialCompletions: &'static str = "TutorialCompletions";
            k_pch_Lighthouse_DBHistory_Bool: &'static str = "dbhistory";
            k_pch_Lighthouse_DisableIMUExceptHMD_Bool: &'static str = "disableimuexcepthmd";
            k_pch_Lighthouse_DisableIMU_Bool: &'static str = "disableimu";
            k_pch_Lighthouse_DisambiguationDebug_Int32: &'static str = "disambiguationdebug";
            k_pch_Lighthouse_EnableBluetooth_Bool: &'static str = "enableBluetooth";
            k_pch_Lighthouse_PowerManagedBaseStations_String: &'static str = "PowerManagedBaseStations";
            k_pch_Lighthouse_PrimaryBasestation_Int32: &'static str = "primarybasestation";
            k_pch_Lighthouse_Section: &'static str = "driver_lighthouse";
            k_pch_Lighthouse_UseDisambiguation_String: &'static str = "usedisambiguation";
            k_pch_MimeType_GameTheater: &'static str = "vr/game_theater";
            k_pch_MimeType_HomeApp: &'static str = "vr/home";
            k_pch_Notifications_DoNotDisturb_Bool: &'static str = "DoNotDisturb";
            k_pch_Notifications_Section: &'static str = "notifications";
            k_pch_Null_DisplayFrequency_Float: &'static str = "displayFrequency";
            k_pch_Null_ModelNumber_String: &'static str = "modelNumber";
            k_pch_Null_RenderHeight_Int32: &'static str = "renderHeight";
            k_pch_Null_RenderWidth_Int32: &'static str = "renderWidth";
            k_pch_Null_SecondsFromVsyncToPhotons_Float: &'static str = "secondsFromVsyncToPhotons";
            k_pch_Null_Section: &'static str = "driver_null";
            k_pch_Null_SerialNumber_String: &'static str = "serialNumber";
            k_pch_Null_WindowHeight_Int32: &'static str = "windowHeight";
            k_pch_Null_WindowWidth_Int32: &'static str = "windowWidth";
            k_pch_Null_WindowX_Int32: &'static str = "windowX";
            k_pch_Null_WindowY_Int32: &'static str = "windowY";
            k_pch_Perf_AllowTimingStore_Bool: &'static str = "allowTimingStore";
            k_pch_Perf_HeuristicActive_Bool: &'static str = "heuristicActive";
            k_pch_Perf_LinuxGPUProfiling_Bool: &'static str = "linuxGPUProfiling";
            k_pch_Perf_NotifyInHMD_Bool: &'static str = "warnInHMD";
            k_pch_Perf_NotifyOnlyOnce_Bool: &'static str = "warnOnlyOnce";
            k_pch_Perf_SaveTimingsOnExit_Bool: &'static str = "saveTimingsOnExit";
            k_pch_Perf_Section: &'static str = "perfcheck";
            k_pch_Perf_TestData_Float: &'static str = "perfTestData";
            k_pch_Power_AutoLaunchSteamVROnButtonPress: &'static str = "autoLaunchSteamVROnButtonPress";
            k_pch_Power_PauseCompositorOnStandby_Bool: &'static str = "pauseCompositorOnStandby";
            k_pch_Power_PowerOffOnExit_Bool: &'static str = "powerOffOnExit";
            k_pch_Power_ReturnToWatchdogTimeout_Float: &'static str = "returnToWatchdogTimeout";
            k_pch_Power_Section: &'static str = "power";
            k_pch_Power_TurnOffControllersTimeout_Float: &'static str = "turnOffControllersTimeout";
            k_pch_Power_TurnOffScreensTimeout_Float: &'static str = "turnOffScreensTimeout";
            k_pch_SteamVR_ActivateMultipleDrivers_Bool: &'static str = "activateMultipleDrivers";
            k_pch_SteamVR_AllowAsyncReprojection_Bool: &'static str = "allowAsyncReprojection";
            k_pch_SteamVR_AllowDisplayLockedMode_Bool: &'static str = "allowDisplayLockedMode";
            k_pch_SteamVR_AllowReprojection_Bool: &'static str = "allowInterleavedReprojection";
            k_pch_SteamVR_AllowSupersampleFiltering_Bool: &'static str = "allowSupersampleFiltering";
            k_pch_SteamVR_BackgroundCameraHeight_Float: &'static str = "backgroundCameraHeight";
            k_pch_SteamVR_BackgroundDomeRadius_Float: &'static str = "backgroundDomeRadius";
            k_pch_SteamVR_BackgroundUseDomeProjection_Bool: &'static str = "backgroundUseDomeProjection";
            k_pch_SteamVR_Background_String: &'static str = "background";
            k_pch_SteamVR_BaseStationPowerManagement_Bool: &'static str = "basestationPowerManagement";
            k_pch_SteamVR_CycleBackgroundImageTimeSec_Int32: &'static str = "CycleBackgroundImageTimeSec";
            k_pch_SteamVR_DebugInput: &'static str = "debugInput";
            k_pch_SteamVR_DebugInputBinding: &'static str = "debugInputBinding";
            k_pch_SteamVR_DebugProcessPipe_String: &'static str = "debugProcessPipe";
            k_pch_SteamVR_DefaultMirrorView_Int32: &'static str = "defaultMirrorView";
            k_pch_SteamVR_DirectModeEdidPid_Int32: &'static str = "directModeEdidPid";
            k_pch_SteamVR_DirectModeEdidVid_Int32: &'static str = "directModeEdidVid";
            k_pch_SteamVR_DirectMode_Bool: &'static str = "directMode";
            k_pch_SteamVR_DisplayDebugX_Int32: &'static str = "displayDebugX";
            k_pch_SteamVR_DisplayDebugY_Int32: &'static str = "displayDebugY";
            k_pch_SteamVR_DisplayDebug_Bool: &'static str = "displayDebug";
            k_pch_SteamVR_EnableHomeApp: &'static str = "enableHomeApp";
            k_pch_SteamVR_EnableLinuxVulkanAsync_Bool: &'static str = "enableLinuxVulkanAsync";
            k_pch_SteamVR_ForceFadeOnBadTracking_Bool: &'static str = "forceFadeOnBadTracking";
            k_pch_SteamVR_ForceReprojection_Bool: &'static str = "forceReprojection";
            k_pch_SteamVR_ForceWindows32bitVRMonitor: &'static str = "forceWindows32BitVRMonitor";
            k_pch_SteamVR_ForcedDriverKey_String: &'static str = "forcedDriver";
            k_pch_SteamVR_ForcedHmdKey_String: &'static str = "forcedHmd";
            k_pch_SteamVR_GridColor_String: &'static str = "gridColor";
            k_pch_SteamVR_HaveStartedTutorialForNativeChaperoneDriver_Bool: &'static str = "haveStartedTutorialForNativeChaperoneDriver";
            k_pch_SteamVR_IPD_Float: &'static str = "ipd";
            k_pch_SteamVR_InputBindingUIBlock: &'static str = "inputBindingUI";
            k_pch_SteamVR_IpdOffset_Float: &'static str = "ipdOffset";
            k_pch_SteamVR_LegacyInputRebinding: &'static str = "legacyInputRebinding";
            k_pch_SteamVR_LogLevel_Int32: &'static str = "loglevel";
            k_pch_SteamVR_MirrorViewGeometry_String: &'static str = "mirrorViewGeometry";
            k_pch_SteamVR_NeverKillProcesses_Bool: &'static str = "neverKillProcesses";
            k_pch_SteamVR_PlayAreaColor_String: &'static str = "playAreaColor";
            k_pch_SteamVR_RenderCameraMode: &'static str = "renderCameraMode";
            k_pch_SteamVR_RequireHmd_String: &'static str = "requireHmd";
            k_pch_SteamVR_RetailDemo_Bool: &'static str = "retailDemo";
            k_pch_SteamVR_Section: &'static str = "steamvr";
            k_pch_SteamVR_SendSystemButtonToAllApps_Bool: &'static str = "sendSystemButtonToAllApps";
            k_pch_SteamVR_ShowMirrorView_Bool: &'static str = "showMirrorView";
            k_pch_SteamVR_ShowStage_Bool: &'static str = "showStage";
            k_pch_SteamVR_SpeakersForwardYawOffsetDegrees_Float: &'static str = "speakersForwardYawOffsetDegrees";
            k_pch_SteamVR_StartCompositorFromAppLaunch_Bool: &'static str = "startCompositorFromAppLaunch";
            k_pch_SteamVR_StartDashboardFromAppLaunch_Bool: &'static str = "startDashboardFromAppLaunch";
            k_pch_SteamVR_StartMonitorFromAppLaunch: &'static str = "startMonitorFromAppLaunch";
            k_pch_SteamVR_StartOverlayAppsFromDashboard_Bool: &'static str = "startOverlayAppsFromDashboard";
            k_pch_SteamVR_SupersampleManualOverride_Bool: &'static str = "supersampleManualOverride";
            k_pch_SteamVR_SupersampleScale_Float: &'static str = "supersampleScale";
            k_pch_SteamVR_UsingSpeakers_Bool: &'static str = "usingSpeakers";
            k_pch_Trackers_Section: &'static str = "trackers";
            k_pch_TrackingOverride_Section: &'static str = "TrackingOverrides";
            k_pch_UserInterface_MinimizeToTray_Bool: &'static str = "MinimizeToTray";
            k_pch_UserInterface_ScreenshotType_Int: &'static str = "screenshotType";
            k_pch_UserInterface_Screenshots_Bool: &'static str = "screenshots";
            k_pch_UserInterface_Section: &'static str = "userinterface";
            k_pch_UserInterface_StatusAlwaysOnTop_Bool: &'static str = "StatusAlwaysOnTop";
            k_pch_WebInterface_Section: &'static str = "WebInterface";
            k_pch_WebInterface_WebEnable_Bool: &'static str = "WebEnable";
            k_pch_WebInterface_WebPort_String: &'static str = "WebPort";
            k_pch_audio_OffPlaybackDevice_String: &'static str = "offPlaybackDevice";
            k_pch_audio_OffRecordDevice_String: &'static str = "offRecordDevice";
            k_pch_audio_OnPlaybackDevice_String: &'static str = "onPlaybackDevice";
            k_pch_audio_OnPlaybackMirrorDevice_String: &'static str = "onPlaybackMirrorDevice";
            k_pch_audio_OnRecordDevice_String: &'static str = "onRecordDevice";
            k_pch_audio_Section: &'static str = "audio";
            k_pch_audio_VIVEHDMIGain: &'static str = "viveHDMIGain";
            k_pch_modelskin_Section: &'static str = "modelskins";
            k_ulInvalidActionHandle: u64 = 0u64;
            k_ulInvalidActionSetHandle: u64 = 0u64;
            k_ulInvalidDriverHandle: u64 = 0u64;
            k_ulInvalidIOBufferHandle: u64 = 0u64;
            k_ulInvalidInputValueHandle: u64 = 0u64;
            k_ulInvalidPropertyContainer: u64 = 0u64;
            k_ulInvalidSpatialAnchorHandle: u32 = 0u32;
            k_ulOverlayHandleInvalid: u64 = 0u64;
            k_unActionPropertyTag: u32 = 32u32;
            k_unBoolPropertyTag: u32 = 4u32;
            k_unControllerStateAxisCount: u32 = 5u32;
            k_unFloatPropertyTag: u32 = 1u32;
            k_unHapticVibrationPropertyTag: u32 = 35u32;
            k_unHiddenAreaPropertyTag: u32 = 30u32;
            k_unHmdMatrix34PropertyTag: u32 = 20u32;
            k_unHmdMatrix44PropertyTag: u32 = 21u32;
            k_unHmdVector3PropertyTag: u32 = 22u32;
            k_unHmdVector4PropertyTag: u32 = 23u32;
            k_unInputValuePropertyTag: u32 = 33u32;
            k_unInt32PropertyTag: u32 = 2u32;
            k_unInvalidPropertyTag: u32 = 0u32;
            k_unMaxActionNameLength: u32 = 64u32;
            k_unMaxActionOriginCount: u32 = 16u32;
            k_unMaxActionSetNameLength: u32 = 64u32;
            k_unMaxApplicationKeyLength: u32 = 128u32;
            k_unMaxDriverDebugResponseSize: u32 = 32768u32;
            k_unMaxOverlayCount: u32 = 64u32;
            k_unMaxOverlayIntersectionMaskPrimitivesCount: u32 = 32u32;
            k_unMaxPropertyStringSize: u32 = 32768u32;
            k_unMaxSettingsKeyLength: u32 = 128u32;
            k_unMaxTrackedDeviceCount: u32 = 64u32;
            k_unNotificationTextMaxSize: u32 = 256u32;
            k_unOpenVRInternalReserved_End: u32 = 10000u32;
            k_unOpenVRInternalReserved_Start: u32 = 1000u32;
            k_unPathHandleInfoTag: u32 = 31u32;
            k_unScreenshotHandleInvalid: u32 = 0u32;
            k_unSkeletonPropertyTag: u32 = 36u32;
            k_unSpatialAnchorPosePropertyTag: u32 = 40u32;
            k_unStringPropertyTag: u32 = 5u32;
            k_unTrackedDeviceIndexInvalid: u32 = 4294967295u32;
            k_unTrackedDeviceIndexOther: u32 = 4294967294u32;
            k_unTrackedDeviceIndex_Hmd: u32 = 0u32;
            k_unUint64PropertyTag: u32 = 3u32;
            k_unVROverlayMaxKeyLength: u32 = 128u32;
            k_unVROverlayMaxNameLength: u32 = 128u32;
            k_unWildcardPropertyTag: u32 = 34u32;
        }
        types {
            #[cfg(feature = "OVR+OpenVR+OpenVR+COpenVRContext")]
            pub COpenVRContext = crate::OVR::OpenVR::OpenVR_COpenVRContext;
        }
        methods {
            static fn GetGenericInterface(pchInterfaceVersion: __il::Gc<__il::Il2CppString>, peError: __il::ByRefMut<crate::OVR::OpenVR::EVRInitError>) -> crate::System::IntPtr;
            static fn GetInitToken() -> u32;
            static fn GetStringForHmdError(error: crate::OVR::OpenVR::EVRInitError) -> __il::Gc<__il::Il2CppString>;
            static fn Init(peError: __il::ByRefMut<crate::OVR::OpenVR::EVRInitError>, eApplicationType: crate::OVR::OpenVR::EVRApplicationType, pchStartupInfo: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::OVR::OpenVR::CVRSystem>;
            static fn InitInternal(peError: __il::ByRefMut<crate::OVR::OpenVR::EVRInitError>, eApplicationType: crate::OVR::OpenVR::EVRApplicationType) -> u32;
            static fn InitInternal2(peError: __il::ByRefMut<crate::OVR::OpenVR::EVRInitError>, eApplicationType: crate::OVR::OpenVR::EVRApplicationType, pchStartupInfo: __il::Gc<__il::Il2CppString>) -> u32;
            static fn IsHmdPresent() -> bool;
            static fn IsInterfaceVersionValid(pchInterfaceVersion: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsRuntimeInstalled() -> bool;
            ctor fn New();
            static fn Shutdown();
            static fn ShutdownInternal();
            inst fn _ctor() = ".ctor";
            static fn get_Applications() -> __il::Gc<crate::OVR::OpenVR::CVRApplications>;
            static fn get_Chaperone() -> __il::Gc<crate::OVR::OpenVR::CVRChaperone>;
            static fn get_ChaperoneSetup() -> __il::Gc<crate::OVR::OpenVR::CVRChaperoneSetup>;
            static fn get_Compositor() -> __il::Gc<crate::OVR::OpenVR::CVRCompositor>;
            static fn get_ExtendedDisplay() -> __il::Gc<crate::OVR::OpenVR::CVRExtendedDisplay>;
            static fn get_Input() -> __il::Gc<crate::OVR::OpenVR::CVRInput>;
            static fn get_OpenVRInternal_ModuleContext() -> __il::Gc<crate::OVR::OpenVR::OpenVR_COpenVRContext>;
            static fn get_Overlay() -> __il::Gc<crate::OVR::OpenVR::CVROverlay>;
            static fn get_RenderModels() -> __il::Gc<crate::OVR::OpenVR::CVRRenderModels>;
            static fn get_Screenshots() -> __il::Gc<crate::OVR::OpenVR::CVRScreenshots>;
            static fn get_Settings() -> __il::Gc<crate::OVR::OpenVR::CVRSettings>;
            static fn get_SpatialAnchors() -> __il::Gc<crate::OVR::OpenVR::CVRSpatialAnchors>;
            static fn get_System() -> __il::Gc<crate::OVR::OpenVR::CVRSystem>;
            static fn get_TrackedCamera() -> __il::Gc<crate::OVR::OpenVR::CVRTrackedCamera>;
            static fn get_VRToken() -> u32;
            static fn set_VRToken(value: u32);
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+OpenVR+COpenVRContext")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "OpenVR/COpenVRContext", feature = "OVR+OpenVR+OpenVR+COpenVRContext")]
    class OpenVR_COpenVRContext: __il::Il2CppObject {
        fields {
            pub m_pVRSystem: __il::Gc<crate::OVR::OpenVR::CVRSystem>,
            pub m_pVRChaperone: __il::Gc<crate::OVR::OpenVR::CVRChaperone>,
            pub m_pVRChaperoneSetup: __il::Gc<crate::OVR::OpenVR::CVRChaperoneSetup>,
            pub m_pVRCompositor: __il::Gc<crate::OVR::OpenVR::CVRCompositor>,
            pub m_pVROverlay: __il::Gc<crate::OVR::OpenVR::CVROverlay>,
            pub m_pVRRenderModels: __il::Gc<crate::OVR::OpenVR::CVRRenderModels>,
            pub m_pVRExtendedDisplay: __il::Gc<crate::OVR::OpenVR::CVRExtendedDisplay>,
            pub m_pVRSettings: __il::Gc<crate::OVR::OpenVR::CVRSettings>,
            pub m_pVRApplications: __il::Gc<crate::OVR::OpenVR::CVRApplications>,
            pub m_pVRScreenshots: __il::Gc<crate::OVR::OpenVR::CVRScreenshots>,
            pub m_pVRTrackedCamera: __il::Gc<crate::OVR::OpenVR::CVRTrackedCamera>,
            pub m_pVRInput: __il::Gc<crate::OVR::OpenVR::CVRInput>,
            pub m_pVRSpatialAnchors: __il::Gc<crate::OVR::OpenVR::CVRSpatialAnchors>,
        }
        methods {
            inst fn CheckClear();
            inst fn Clear();
            ctor fn New();
            inst fn VRApplications() -> __il::Gc<crate::OVR::OpenVR::CVRApplications>;
            inst fn VRChaperone() -> __il::Gc<crate::OVR::OpenVR::CVRChaperone>;
            inst fn VRChaperoneSetup() -> __il::Gc<crate::OVR::OpenVR::CVRChaperoneSetup>;
            inst fn VRCompositor() -> __il::Gc<crate::OVR::OpenVR::CVRCompositor>;
            inst fn VRExtendedDisplay() -> __il::Gc<crate::OVR::OpenVR::CVRExtendedDisplay>;
            inst fn VRInput() -> __il::Gc<crate::OVR::OpenVR::CVRInput>;
            inst fn VROverlay() -> __il::Gc<crate::OVR::OpenVR::CVROverlay>;
            inst fn VRRenderModels() -> __il::Gc<crate::OVR::OpenVR::CVRRenderModels>;
            inst fn VRScreenshots() -> __il::Gc<crate::OVR::OpenVR::CVRScreenshots>;
            inst fn VRSettings() -> __il::Gc<crate::OVR::OpenVR::CVRSettings>;
            inst fn VRSpatialAnchors() -> __il::Gc<crate::OVR::OpenVR::CVRSpatialAnchors>;
            inst fn VRSystem() -> __il::Gc<crate::OVR::OpenVR::CVRSystem>;
            inst fn VRTrackedCamera() -> __il::Gc<crate::OVR::OpenVR::CVRTrackedCamera>;
            inst fn _ctor() = ".ctor";
        }
    }
}
