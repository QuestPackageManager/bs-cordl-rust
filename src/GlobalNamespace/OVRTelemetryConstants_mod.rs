use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRTelemetryConstants")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants", feature = "OVRTelemetryConstants")]
    class OVRTelemetryConstants: __il::Il2CppObject {
        types {
            #[cfg(feature = "OVRTelemetryConstants+BB")]
            pub BB = crate::GlobalNamespace::OVRTelemetryConstants_BB;
            #[cfg(feature = "OVRTelemetryConstants+Editor")]
            pub Editor = crate::GlobalNamespace::OVRTelemetryConstants_Editor;
            #[cfg(feature = "OVRTelemetryConstants+Feedback")]
            pub Feedback = crate::GlobalNamespace::OVRTelemetryConstants_Feedback;
            #[cfg(feature = "OVRTelemetryConstants+GuidedSetup")]
            pub GuidedSetup = crate::GlobalNamespace::OVRTelemetryConstants_GuidedSetup;
            #[cfg(feature = "OVRTelemetryConstants+OVRManager")]
            pub OVRManager = crate::GlobalNamespace::OVRTelemetryConstants_OVRManager;
            #[cfg(feature = "OVRTelemetryConstants+ProjectSettings")]
            pub ProjectSettings = crate::GlobalNamespace::OVRTelemetryConstants_ProjectSettings;
            #[cfg(feature = "OVRTelemetryConstants+Scene")]
            pub Scene = crate::GlobalNamespace::OVRTelemetryConstants_Scene;
            #[cfg(feature = "OVRTelemetryConstants+Utils")]
            pub Utils = crate::GlobalNamespace::OVRTelemetryConstants_Utils;
            #[cfg(feature = "OVRTelemetryConstants+XRSim")]
            pub XRSim = crate::GlobalNamespace::OVRTelemetryConstants_XRSim;
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+BB")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/BB", feature = "OVRTelemetryConstants+BB")]
    class OVRTelemetryConstants_BB: __il::Il2CppObject {
        types {
            #[cfg(feature = "OVRTelemetryConstants+BB+AnnotationType")]
            pub AnnotationType = crate::GlobalNamespace::OVRTelemetryConstants_BB_AnnotationType;
            #[cfg(feature = "OVRTelemetryConstants+BB+MarkerId")]
            pub MarkerId = crate::GlobalNamespace::OVRTelemetryConstants_BB_MarkerId;
            #[cfg(feature = "OVRTelemetryConstants+BB+Origins")]
            pub Origins = crate::GlobalNamespace::OVRTelemetryConstants_BB_Origins;
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+BB+AnnotationType")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/BB/AnnotationType", feature = "OVRTelemetryConstants+BB+AnnotationType")]
    class OVRTelemetryConstants_BB_AnnotationType: __il::Il2CppObject {
        consts {
            ActionTrigger: &'static str = "action_trigger";
            BlockId: &'static str = "BlockId";
            BlockName: &'static str = "BlockName";
            BlocksCount: &'static str = "BlocksCount";
            Error: &'static str = "error";
            InstallationRoutineData: &'static str = "InstallationRoutineData";
            InstallationRoutineId: &'static str = "InstallationRoutineId";
            InstanceId: &'static str = "InstanceId";
            SceneSizeInB: &'static str = "SceneSizeInB";
            Version: &'static str = "Version";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+BB+MarkerId")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/BB/MarkerId", feature = "OVRTelemetryConstants+BB+MarkerId")]
    class OVRTelemetryConstants_BB_MarkerId: __il::Il2CppObject {
        consts {
            AddBlock: i32 = 163060420i32;
            InstallBlockData: i32 = 163065449i32;
            InstallSDK: i32 = 163067801i32;
            OpenSceneWithBlock: i32 = 163063649i32;
            OpenWindow: i32 = 163062905i32;
            RemoveSDK: i32 = 163067560i32;
            RunBlock: i32 = 163063912i32;
            UpdateBlock: i32 = 163064521i32;
            VariantsWindowFlow: i32 = 163065580i32;
            VariantsWindowOpen: i32 = 163068476i32;
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+BB+Origins")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/BB/Origins", feature = "OVRTelemetryConstants+BB+Origins")]
    class OVRTelemetryConstants_BB_Origins: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+Editor")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/Editor", feature = "OVRTelemetryConstants+Editor")]
    class OVRTelemetryConstants_Editor: __il::Il2CppObject {
        types {
            #[cfg(feature = "OVRTelemetryConstants+Editor+AnnotationType")]
            pub AnnotationType = crate::GlobalNamespace::OVRTelemetryConstants_Editor_AnnotationType;
            #[cfg(feature = "OVRTelemetryConstants+Editor+AnnotationVariant")]
            pub AnnotationVariant = crate::GlobalNamespace::OVRTelemetryConstants_Editor_AnnotationVariant;
            #[cfg(feature = "OVRTelemetryConstants+Editor+MarkerId")]
            pub MarkerId = crate::GlobalNamespace::OVRTelemetryConstants_Editor_MarkerId;
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+Editor+AnnotationType")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/Editor/AnnotationType", feature = "OVRTelemetryConstants+Editor+AnnotationType")]
    class OVRTelemetryConstants_Editor_AnnotationType: __il::Il2CppObject {
        consts {
            AssemblyName: &'static str = "AssemblyName";
            ComponentName: &'static str = "ComponentName";
            Origin: &'static str = "Origin";
            UsesProSkin: &'static str = "UsesProSkin";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+Editor+AnnotationVariant")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/Editor/AnnotationVariant")]
    enum OVRTelemetryConstants_Editor_AnnotationVariant: i32 {
        Optional = 1i32,
        Required = 0i32,
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+Editor+MarkerId")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/Editor/MarkerId", feature = "OVRTelemetryConstants+Editor+MarkerId")]
    class OVRTelemetryConstants_Editor_MarkerId: __il::Il2CppObject {
        consts {
            Build: i32 = 163066733i32;
            ComponentAdd: i32 = 163060094i32;
            FeaturesInScene: i32 = 163069415i32;
            Start: i32 = 163067235i32;
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+Feedback")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/Feedback", feature = "OVRTelemetryConstants+Feedback")]
    class OVRTelemetryConstants_Feedback: __il::Il2CppObject {
        types {
            #[cfg(feature = "OVRTelemetryConstants+Feedback+AnnotationType")]
            pub AnnotationType = crate::GlobalNamespace::OVRTelemetryConstants_Feedback_AnnotationType;
            #[cfg(feature = "OVRTelemetryConstants+Feedback+MarkerId")]
            pub MarkerId = crate::GlobalNamespace::OVRTelemetryConstants_Feedback_MarkerId;
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+Feedback+AnnotationType")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/Feedback/AnnotationType", feature = "OVRTelemetryConstants+Feedback+AnnotationType")]
    class OVRTelemetryConstants_Feedback_AnnotationType: __il::Il2CppObject {
        consts {
            ToolName: &'static str = "ToolName";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+Feedback+MarkerId")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/Feedback/MarkerId", feature = "OVRTelemetryConstants+Feedback+MarkerId")]
    class OVRTelemetryConstants_Feedback_MarkerId: __il::Il2CppObject {
        consts {
            SubmitFeedback: i32 = 163059978i32;
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+GuidedSetup")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/GuidedSetup", feature = "OVRTelemetryConstants+GuidedSetup")]
    class OVRTelemetryConstants_GuidedSetup: __il::Il2CppObject {
        types {
            #[cfg(feature = "OVRTelemetryConstants+GuidedSetup+AnnotationType")]
            pub AnnotationType = crate::GlobalNamespace::OVRTelemetryConstants_GuidedSetup_AnnotationType;
            #[cfg(feature = "OVRTelemetryConstants+GuidedSetup+MarkerId")]
            pub MarkerId = crate::GlobalNamespace::OVRTelemetryConstants_GuidedSetup_MarkerId;
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+GuidedSetup+AnnotationType")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/GuidedSetup/AnnotationType", feature = "OVRTelemetryConstants+GuidedSetup+AnnotationType")]
    class OVRTelemetryConstants_GuidedSetup_AnnotationType: __il::Il2CppObject {
        consts {
            HasAppId: &'static str = "app_id_exist";
            HasNewVersionAvailable: &'static str = "new_version_available";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+GuidedSetup+MarkerId")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/GuidedSetup/MarkerId", feature = "OVRTelemetryConstants+GuidedSetup+MarkerId")]
    class OVRTelemetryConstants_GuidedSetup_MarkerId: __il::Il2CppObject {
        consts {
            SetAppIdFromGuidedSetup: i32 = 163061548i32;
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+OVRManager")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/OVRManager", feature = "OVRTelemetryConstants+OVRManager")]
    class OVRTelemetryConstants_OVRManager: __il::Il2CppObject {
        types {
            #[cfg(feature = "OVRTelemetryConstants+OVRManager+AnnotationTypes")]
            pub AnnotationTypes = crate::GlobalNamespace::OVRTelemetryConstants_OVRManager_AnnotationTypes;
            #[cfg(feature = "OVRTelemetryConstants+OVRManager+ConsentOrigins")]
            pub ConsentOrigins = crate::GlobalNamespace::OVRTelemetryConstants_OVRManager_ConsentOrigins;
            #[cfg(feature = "OVRTelemetryConstants+OVRManager+MarkerId")]
            pub MarkerId = crate::GlobalNamespace::OVRTelemetryConstants_OVRManager_MarkerId;
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+OVRManager+AnnotationTypes")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/OVRManager/AnnotationTypes", feature = "OVRTelemetryConstants+OVRManager+AnnotationTypes")]
    class OVRTelemetryConstants_OVRManager_AnnotationTypes: __il::Il2CppObject {
        consts {
            BatchMode: &'static str = "BatchMode";
            Origin: &'static str = "Origin";
            ProcessorType: &'static str = "ProcessorType";
            ProjectGuid: &'static str = "ProjectGuid";
            ProjectName: &'static str = "ProjectName";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+OVRManager+ConsentOrigins")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/OVRManager/ConsentOrigins")]
    enum OVRTelemetryConstants_OVRManager_ConsentOrigins: i32 {
        Legacy = 2i32,
        Popup = 0i32,
        Settings = 1i32,
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+OVRManager+MarkerId")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/OVRManager/MarkerId", feature = "OVRTelemetryConstants+OVRManager+MarkerId")]
    class OVRTelemetryConstants_OVRManager_MarkerId: __il::Il2CppObject {
        consts {
            Consent: i32 = 163056770i32;
            Init: i32 = 163069401i32;
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+ProjectSettings")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/ProjectSettings", feature = "OVRTelemetryConstants+ProjectSettings")]
    class OVRTelemetryConstants_ProjectSettings: __il::Il2CppObject {
        types {
            #[cfg(feature = "OVRTelemetryConstants+ProjectSettings+AnnotationType")]
            pub AnnotationType = crate::GlobalNamespace::OVRTelemetryConstants_ProjectSettings_AnnotationType;
            #[cfg(feature = "OVRTelemetryConstants+ProjectSettings+DepthSubmissionMode")]
            pub DepthSubmissionMode = crate::GlobalNamespace::OVRTelemetryConstants_ProjectSettings_DepthSubmissionMode;
            #[cfg(feature = "OVRTelemetryConstants+ProjectSettings+FoveatedRenderingAPI")]
            pub FoveatedRenderingAPI = crate::GlobalNamespace::OVRTelemetryConstants_ProjectSettings_FoveatedRenderingAPI;
            #[cfg(feature = "OVRTelemetryConstants+ProjectSettings+FoveatedRenderingMode")]
            pub FoveatedRenderingMode = crate::GlobalNamespace::OVRTelemetryConstants_ProjectSettings_FoveatedRenderingMode;
            #[cfg(feature = "OVRTelemetryConstants+ProjectSettings+MarkerId")]
            pub MarkerId = crate::GlobalNamespace::OVRTelemetryConstants_ProjectSettings_MarkerId;
            #[cfg(feature = "OVRTelemetryConstants+ProjectSettings+RenderThreadingMode")]
            pub RenderThreadingMode = crate::GlobalNamespace::OVRTelemetryConstants_ProjectSettings_RenderThreadingMode;
            #[cfg(feature = "OVRTelemetryConstants+ProjectSettings+RenderingPath")]
            pub RenderingPath = crate::GlobalNamespace::OVRTelemetryConstants_ProjectSettings_RenderingPath;
            #[cfg(feature = "OVRTelemetryConstants+ProjectSettings+XrPlugin")]
            pub XrPlugin = crate::GlobalNamespace::OVRTelemetryConstants_ProjectSettings_XrPlugin;
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+ProjectSettings+AnnotationType")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/ProjectSettings/AnnotationType", feature = "OVRTelemetryConstants+ProjectSettings+AnnotationType")]
    class OVRTelemetryConstants_ProjectSettings_AnnotationType: __il::Il2CppObject {
        consts {
            RenderThreadingMode: &'static str = "render_threading_mode";
            RenderingPath: &'static str = "rendering_path";
            XrPluginType: &'static str = "xr_plugin_type";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+ProjectSettings+DepthSubmissionMode")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/ProjectSettings/DepthSubmissionMode")]
    enum OVRTelemetryConstants_ProjectSettings_DepthSubmissionMode: i32 {
        Depth16Bit = 2i32,
        Depth24Bit = 3i32,
        None = 1i32,
        Unknown = 0i32,
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+ProjectSettings+FoveatedRenderingAPI")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/ProjectSettings/FoveatedRenderingAPI")]
    enum OVRTelemetryConstants_ProjectSettings_FoveatedRenderingAPI: i32 {
        Legacy = 1i32,
        SRP = 2i32,
        Unknown = 0i32,
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+ProjectSettings+FoveatedRenderingMode")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/ProjectSettings/FoveatedRenderingMode")]
    enum OVRTelemetryConstants_ProjectSettings_FoveatedRenderingMode: i32 {
        EyeTrackedFoveatedRendering = 2i32,
        FixedFoveatedRendering = 1i32,
        Unknown = 0i32,
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+ProjectSettings+MarkerId")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/ProjectSettings/MarkerId", feature = "OVRTelemetryConstants+ProjectSettings+MarkerId")]
    class OVRTelemetryConstants_ProjectSettings_MarkerId: __il::Il2CppObject {
        consts {
            RenderThreadingMode: i32 = 163060994i32;
            RenderingPath: i32 = 163068301i32;
            XrPluginType: i32 = 163069107i32;
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+ProjectSettings+RenderThreadingMode")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/ProjectSettings/RenderThreadingMode")]
    enum OVRTelemetryConstants_ProjectSettings_RenderThreadingMode: i32 {
        LegacyGraphicsJobs = 2i32,
        Multithreaded = 1i32,
        NativeGraphicsJobs = 3i32,
        Unknown = 0i32,
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+ProjectSettings+RenderingPath")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/ProjectSettings/RenderingPath")]
    enum OVRTelemetryConstants_ProjectSettings_RenderingPath: i32 {
        Deferred = 3i32,
        Forward = 1i32,
        ForwardPlus = 2i32,
        Unknown = 0i32,
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+ProjectSettings+XrPlugin")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/ProjectSettings/XrPlugin")]
    enum OVRTelemetryConstants_ProjectSettings_XrPlugin: i32 {
        Oculus = 1i32,
        OpenXR = 2i32,
        Unknown = 0i32,
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+Scene")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/Scene", feature = "OVRTelemetryConstants+Scene")]
    class OVRTelemetryConstants_Scene: __il::Il2CppObject {
        types {
            #[cfg(feature = "OVRTelemetryConstants+Scene+AnnotationType")]
            pub AnnotationType = crate::GlobalNamespace::OVRTelemetryConstants_Scene_AnnotationType;
            #[cfg(feature = "OVRTelemetryConstants+Scene+MarkerId")]
            pub MarkerId = crate::GlobalNamespace::OVRTelemetryConstants_Scene_MarkerId;
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+Scene+AnnotationType")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/Scene/AnnotationType", feature = "OVRTelemetryConstants+Scene+AnnotationType")]
    class OVRTelemetryConstants_Scene_AnnotationType: __il::Il2CppObject {
        consts {
            ActiveRoomsOnly: &'static str = "active_rooms_only";
            BuildTarget: &'static str = "BuildTarget";
            EnabledSettings: &'static str = "FeaturesSupportInSettings";
            Features: &'static str = "Features";
            Guid: &'static str = "Guid";
            RuntimePlatform: &'static str = "RuntimePlatform";
            UsingBasicPrefabs: &'static str = "basic_prefabs";
            UsingPrefabOverrides: &'static str = "prefab_overrides";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+Scene+MarkerId")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/Scene/MarkerId", feature = "OVRTelemetryConstants+Scene+MarkerId")]
    class OVRTelemetryConstants_Scene_MarkerId: __il::Il2CppObject {
        consts {
            SceneClose: i32 = 163068562i32;
            SceneOpen: i32 = 163063049i32;
            UseDefaultSceneModelLoader: i32 = 163059869i32;
            UseOVRSceneManager: i32 = 163061745i32;
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+Utils")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/Utils", feature = "OVRTelemetryConstants+Utils")]
    class OVRTelemetryConstants_Utils: __il::Il2CppObject {
        types {
            #[cfg(feature = "OVRTelemetryConstants+Utils+AnnotationType")]
            pub AnnotationType = crate::GlobalNamespace::OVRTelemetryConstants_Utils_AnnotationType;
            #[cfg(feature = "OVRTelemetryConstants+Utils+MarkerId")]
            pub MarkerId = crate::GlobalNamespace::OVRTelemetryConstants_Utils_MarkerId;
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+Utils+AnnotationType")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/Utils/AnnotationType", feature = "OVRTelemetryConstants+Utils+AnnotationType")]
    class OVRTelemetryConstants_Utils_AnnotationType: __il::Il2CppObject {
        consts {
            ContentType: &'static str = "content_type";
            ErrorMessage: &'static str = "error_message";
            StatusCode: &'static str = "status_code";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+Utils+MarkerId")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/Utils/MarkerId", feature = "OVRTelemetryConstants+Utils+MarkerId")]
    class OVRTelemetryConstants_Utils_MarkerId: __il::Il2CppObject {
        consts {
            DownloadContent: i32 = 163067281i32;
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+XRSim")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/XRSim", feature = "OVRTelemetryConstants+XRSim")]
    class OVRTelemetryConstants_XRSim: __il::Il2CppObject {
        types {
            #[cfg(feature = "OVRTelemetryConstants+XRSim+AnnotationType")]
            pub AnnotationType = crate::GlobalNamespace::OVRTelemetryConstants_XRSim_AnnotationType;
            #[cfg(feature = "OVRTelemetryConstants+XRSim+MarkerId")]
            pub MarkerId = crate::GlobalNamespace::OVRTelemetryConstants_XRSim_MarkerId;
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+XRSim+AnnotationType")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/XRSim/AnnotationType", feature = "OVRTelemetryConstants+XRSim+AnnotationType")]
    class OVRTelemetryConstants_XRSim_AnnotationType: __il::Il2CppObject {
        consts {
            Action: &'static str = "action";
            EngineXRSimSession: &'static str = "engine_xrsim_session";
            IsActive: &'static str = "active";
            XRSimEnabled: &'static str = "xrsimenabled";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTelemetryConstants+XRSim+MarkerId")]
cordl_type! {
    #[il2cpp("", "OVRTelemetryConstants/XRSim/MarkerId", feature = "OVRTelemetryConstants+XRSim+MarkerId")]
    class OVRTelemetryConstants_XRSim_MarkerId: __il::Il2CppObject {
        consts {
            EditorRun: i32 = 163063015i32;
            SESInteraction: i32 = 163056472i32;
            ToggleState: i32 = 163059165i32;
        }
    }
}
