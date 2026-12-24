use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+ApiLayers")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "ApiLayers", feature = "UnityEngine+XR+OpenXR+ApiLayers")]
    class ApiLayers: __il::Il2CppObject {
        fields {
            pub m_Collection: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::XR::OpenXR::ApiLayers_ApiLayer>>,
        }
        consts {
            k_EditorApiLayersDir: &'static str = "APILayers~";
            k_EditorXrDir: &'static str = "XR";
            k_FileFormatVersion: &'static str = "1.0.0";
            k_JsonExt: &'static str = ".json";
            k_LibraryPathPrefix: &'static str = "./";
            k_LogPrefix: &'static str = "[OpenXR API Layers] ";
            k_OpenXRApiMajorVersionFallback: &'static str = "1";
            k_RuntimeApiLayersPath: &'static str = "api_layers";
            k_RuntimeExplicitLayersDir: &'static str = "explicit.d";
            k_RuntimeOpenXRPath: &'static str = "openxr";
        }
        types {
            #[cfg(feature = "UnityEngine+XR+OpenXR+ApiLayers+AndroidPlatformSupport")]
            pub AndroidPlatformSupport = crate::UnityEngine::XR::OpenXR::ApiLayers_AndroidPlatformSupport;
            #[cfg(feature = "UnityEngine+XR+OpenXR+ApiLayers+ApiDumpLogSupport")]
            pub ApiDumpLogSupport = crate::UnityEngine::XR::OpenXR::ApiLayers_ApiDumpLogSupport;
            #[cfg(feature = "UnityEngine+XR+OpenXR+ApiLayers+ApiLayer")]
            pub ApiLayer = crate::UnityEngine::XR::OpenXR::ApiLayers_ApiLayer;
            #[cfg(feature = "UnityEngine+XR+OpenXR+ApiLayers+ApiLayerJson")]
            pub ApiLayerJson = crate::UnityEngine::XR::OpenXR::ApiLayers_ApiLayerJson;
            #[cfg(feature = "UnityEngine+XR+OpenXR+ApiLayers+ApiLayerManifestJson")]
            pub ApiLayerManifestJson = crate::UnityEngine::XR::OpenXR::ApiLayers_ApiLayerManifestJson;
            #[cfg(feature = "UnityEngine+XR+OpenXR+ApiLayers+CoreValidationLogSupport")]
            pub CoreValidationLogSupport = crate::UnityEngine::XR::OpenXR::ApiLayers_CoreValidationLogSupport;
            #[cfg(feature = "UnityEngine+XR+OpenXR+ApiLayers+FileProcessor")]
            pub FileProcessor = crate::UnityEngine::XR::OpenXR::ApiLayers_FileProcessor;
            #[cfg(feature = "UnityEngine+XR+OpenXR+ApiLayers+IPlatformSupport")]
            IPlatformSupport = crate::UnityEngine::XR::OpenXR::ApiLayers_IPlatformSupport;
            #[cfg(feature = "UnityEngine+XR+OpenXR+ApiLayers+ISupport")]
            ISupport = crate::UnityEngine::XR::OpenXR::ApiLayers_ISupport;
            #[cfg(feature = "UnityEngine+XR+OpenXR+ApiLayers+LogSupport")]
            pub LogSupport = crate::UnityEngine::XR::OpenXR::ApiLayers_LogSupport;
            #[cfg(feature = "UnityEngine+XR+OpenXR+ApiLayers+WindowsPlatformSupport")]
            pub WindowsPlatformSupport = crate::UnityEngine::XR::OpenXR::ApiLayers_WindowsPlatformSupport;
        }
        methods {
            inst fn Exists(layerName: __il::Gc<__il::Il2CppString>, libraryArchitecture: crate::System::Runtime::InteropServices::Architecture) -> bool;
            static fn GetExplicitLayersDir() -> __il::Gc<__il::Il2CppString>;
            inst fn IsEnabled_Architecture0(layerName: __il::Gc<__il::Il2CppString>, libraryArchitecture: crate::System::Runtime::InteropServices::Architecture) -> bool = "IsEnabled";
            inst fn IsEnabled_Il2CppString1(layerName: __il::Gc<__il::Il2CppString>) -> bool = "IsEnabled";
            ctor fn New();
            inst fn SetEnabled_ApiLayers_ApiLayer__cordl_bool1(apiLayer: crate::UnityEngine::XR::OpenXR::ApiLayers_ApiLayer, enabled: bool) = "SetEnabled";
            inst fn SetEnabled_Il2CppString_Architecture__cordl_bool0(layerName: __il::Gc<__il::Il2CppString>, libraryArchitecture: crate::System::Runtime::InteropServices::Architecture, enabled: bool) = "SetEnabled";
            inst fn SetEnabled_Il2CppString__cordl_bool2(layerName: __il::Gc<__il::Il2CppString>, enabled: bool) = "SetEnabled";
            inst fn SetIndex_ApiLayers_ApiLayer_i32_2(apiLayer: crate::UnityEngine::XR::OpenXR::ApiLayers_ApiLayer, destinationIndex: i32) -> bool = "SetIndex";
            inst fn SetIndex_Il2CppString_Architecture_i32_1(layerName: __il::Gc<__il::Il2CppString>, libraryArchitecture: crate::System::Runtime::InteropServices::Architecture, destinationIndex: i32) -> bool = "SetIndex";
            inst fn SetIndex_i32_i32_0(originalIndex: i32, destinationIndex: i32) -> bool = "SetIndex";
            inst fn _ctor() = ".ctor";
            inst fn get_collection() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::UnityEngine::XR::OpenXR::ApiLayers_ApiLayer>>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+ApiLayers+AndroidPlatformSupport")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "ApiLayers/AndroidPlatformSupport", feature = "UnityEngine+XR+OpenXR+ApiLayers+AndroidPlatformSupport")]
    class ApiLayers_AndroidPlatformSupport: __il::Il2CppObject {
        implements {
            crate::UnityEngine::XR::OpenXR::ApiLayers_IPlatformSupport,
            crate::UnityEngine::XR::OpenXR::ApiLayers_ISupport,
        }
        consts {
            k_AndroidApiLayersPath: &'static str = "AndroidLayers";
            k_Arm64Arch: &'static str = "arm64-v8a";
            k_OpenXRPackageName: &'static str = "com.unity.xr.openxr";
            k_SoExt: &'static str = ".so";
        }
        methods {
            inst fn GetApiLayersDir() -> __il::Gc<__il::Il2CppString>;
            inst fn GetBundleDir() -> __il::Gc<__il::Il2CppString>;
            inst fn GetExpectedArchitectureImportString(architecture: crate::System::Runtime::InteropServices::Architecture) -> __il::Gc<__il::Il2CppString>;
            inst fn GetSupportedArchitectures() -> __il::Gc<__il::Il2CppArray<crate::System::Runtime::InteropServices::Architecture>>;
            inst fn GetSupportedExtensions() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            ctor fn New();
            inst fn Setup(hookGetInstanceProcAddr: crate::System::IntPtr);
            inst fn Teardown(xrInstance: u64);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+ApiLayers+ApiDumpLogSupport")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "ApiLayers/ApiDumpLogSupport", feature = "UnityEngine+XR+OpenXR+ApiLayers+ApiDumpLogSupport")]
    class ApiLayers_ApiDumpLogSupport: crate::UnityEngine::XR::OpenXR::ApiLayers_LogSupport {
        consts {
            k_LayerName: &'static str = "XR_APILAYER_LUNARG_api_dump";
            k_LogFileNameConst: &'static str = "api_dump_logs.txt";
            k_LogPrefixConst: &'static str = "[API Dump] ";
            k_WindowsExportTypeEnvVar: &'static str = "XR_API_DUMP_EXPORT_TYPE";
            k_WindowsFileEnvVar: &'static str = "XR_API_DUMP_FILE_NAME";
        }
        methods {
            static fn AddSupport();
            ctor fn New();
            virtual(10) fn SetupLog();
            inst fn SetupWindowsLog();
            virtual(9) fn Teardown(xrInstance: u64);
            inst fn TeardownWindowsLog();
            inst fn _ctor() = ".ctor";
            virtual(6) fn get_LogFileName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_LogPrefix() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+ApiLayers+ApiLayer")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "ApiLayers/ApiLayer", feature = "UnityEngine+XR+OpenXR+ApiLayers+ApiLayer")]
    struct ApiLayers_ApiLayer {
        fields {
            pub m_Json: crate::UnityEngine::XR::OpenXR::ApiLayers_ApiLayerJson,
            pub m_JsonFileName: __il::Gc<__il::Il2CppString>,
            pub m_LibraryArchitecture: crate::System::Runtime::InteropServices::Architecture,
            pub m_IsEnabled: bool,
        }
        methods {
            inst fn _ctor(json: crate::UnityEngine::XR::OpenXR::ApiLayers_ApiLayerJson, jsonFileName: __il::Gc<__il::Il2CppString>, libraryArchitecture: crate::System::Runtime::InteropServices::Architecture, isEnabled: bool) = ".ctor";
            inst fn get_apiVersion() -> __il::Gc<__il::Il2CppString>;
            inst fn get_description() -> __il::Gc<__il::Il2CppString>;
            inst fn get_implementationVersion() -> __il::Gc<__il::Il2CppString>;
            inst fn get_isEnabled() -> bool;
            inst fn get_jsonFileName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_libraryArchitecture() -> crate::System::Runtime::InteropServices::Architecture;
            inst fn get_libraryPath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn set_isEnabled(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+ApiLayers+ApiLayerJson")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "ApiLayers/ApiLayerJson", feature = "UnityEngine+XR+OpenXR+ApiLayers+ApiLayerJson")]
    struct ApiLayers_ApiLayerJson {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub library_path: __il::Gc<__il::Il2CppString>,
            pub api_version: __il::Gc<__il::Il2CppString>,
            pub implementation_version: __il::Gc<__il::Il2CppString>,
            pub description: __il::Gc<__il::Il2CppString>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+ApiLayers+ApiLayerManifestJson")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "ApiLayers/ApiLayerManifestJson", feature = "UnityEngine+XR+OpenXR+ApiLayers+ApiLayerManifestJson")]
    struct ApiLayers_ApiLayerManifestJson {
        fields {
            pub file_format_version: __il::Gc<__il::Il2CppString>,
            pub api_layer: crate::UnityEngine::XR::OpenXR::ApiLayers_ApiLayerJson,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+ApiLayers+CoreValidationLogSupport")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "ApiLayers/CoreValidationLogSupport", feature = "UnityEngine+XR+OpenXR+ApiLayers+CoreValidationLogSupport")]
    class ApiLayers_CoreValidationLogSupport: crate::UnityEngine::XR::OpenXR::ApiLayers_LogSupport {
        consts {
            k_LayerName: &'static str = "XR_APILAYER_LUNARG_core_validation";
            k_LogFileNameConst: &'static str = "core_validation_logs.txt";
            k_LogPrefixConst: &'static str = "[Validation Core] ";
            k_WindowsExportTypeEnvVar: &'static str = "XR_CORE_VALIDATION_EXPORT_TYPE";
            k_WindowsFileEnvVar: &'static str = "XR_CORE_VALIDATION_FILE_NAME";
        }
        methods {
            static fn AddSupport();
            ctor fn New();
            virtual(10) fn SetupLog();
            inst fn SetupWindowsLog();
            virtual(9) fn Teardown(xrInstance: u64);
            inst fn TeardownWindowsLog();
            inst fn _ctor() = ".ctor";
            virtual(6) fn get_LogFileName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_LogPrefix() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+ApiLayers+FileProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "ApiLayers/FileProcessor", feature = "UnityEngine+XR+OpenXR+ApiLayers+FileProcessor")]
    class ApiLayers_FileProcessor: __il::Il2CppObject {
        methods {
            static fn CleanupApiLayerFiles(layerName: __il::Gc<__il::Il2CppString>, jsonPath: __il::Gc<__il::Il2CppString>);
            static fn CopyApiLayerFiles(jsonPath: __il::Gc<__il::Il2CppString>, libraryPath: __il::Gc<__il::Il2CppString>, libraryArchitecture: crate::System::Runtime::InteropServices::Architecture, platformSupport: __il::Gc<crate::UnityEngine::XR::OpenXR::ApiLayers_IPlatformSupport>, layerManifest: __il::ByRefMut<crate::UnityEngine::XR::OpenXR::ApiLayers_ApiLayerManifestJson>) -> bool;
            static fn ResolveLibraryPath(jsonPath: __il::Gc<__il::Il2CppString>, libraryPath: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+ApiLayers+IPlatformSupport")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "ApiLayers/IPlatformSupport", feature = "UnityEngine+XR+OpenXR+ApiLayers+IPlatformSupport")]
    interface ApiLayers_IPlatformSupport, contract = ApiLayers_IPlatformSupport_Methods {
        implements {
            crate::UnityEngine::XR::OpenXR::ApiLayers_ISupport,
        }
        methods {
            virtual(0) fn GetApiLayersDir() -> __il::Gc<__il::Il2CppString>;
            virtual(1) fn GetBundleDir() -> __il::Gc<__il::Il2CppString>;
            virtual(2) fn GetSupportedArchitectures() -> __il::Gc<__il::Il2CppArray<crate::System::Runtime::InteropServices::Architecture>>;
            virtual(3) fn GetSupportedExtensions() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+ApiLayers+ISupport")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "ApiLayers/ISupport", feature = "UnityEngine+XR+OpenXR+ApiLayers+ISupport")]
    interface ApiLayers_ISupport, contract = ApiLayers_ISupport_Methods {
        methods {
            virtual(0) fn Setup(hookGetInstanceProcAddr: crate::System::IntPtr);
            virtual(1) fn Teardown(xrInstance: u64);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+ApiLayers+LogSupport")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "ApiLayers/LogSupport", feature = "UnityEngine+XR+OpenXR+ApiLayers+LogSupport")]
    class ApiLayers_LogSupport: __il::Il2CppObject, contract = ApiLayers_LogSupport_Methods {
        implements {
            crate::UnityEngine::XR::OpenXR::ApiLayers_ISupport,
        }
        fields {
            pub m_LogFilePath: __il::Gc<__il::Il2CppString>,
        }
        consts {
            k_LogsDir: &'static str = "Logs~";
            k_NewLineChar: __il::Il2CppChar = __il::Il2CppChar('\n' as u16);
            k_TextExportType: &'static str = "text";
        }
        methods {
            inst fn GetDefaultLogPath() -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn ProcessLog();
            inst fn ProcessLogFile(filePath: __il::Gc<__il::Il2CppString>, maxLines: i32);
            virtual(8) fn Setup(hookGetInstanceProcAddr: crate::System::IntPtr);
            abstract(10) fn SetupLog();
            virtual(9) fn Teardown(xrInstance: u64);
            inst fn _ctor() = ".ctor";
            abstract(6) fn get_LogFileName() -> __il::Gc<__il::Il2CppString>;
            abstract(7) fn get_LogPrefix() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+ApiLayers+WindowsPlatformSupport")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "ApiLayers/WindowsPlatformSupport", feature = "UnityEngine+XR+OpenXR+ApiLayers+WindowsPlatformSupport")]
    class ApiLayers_WindowsPlatformSupport: __il::Il2CppObject {
        implements {
            crate::UnityEngine::XR::OpenXR::ApiLayers_IPlatformSupport,
            crate::UnityEngine::XR::OpenXR::ApiLayers_ISupport,
        }
        fields {
            pub m_OriginalEnabledLayersPath: __il::Gc<__il::Il2CppString>,
        }
        consts {
            k_ApiLayerPathVar: &'static str = "XR_API_LAYER_PATH";
            k_DllExt: &'static str = ".dll";
            k_OpenXRPackageName: &'static str = "com.unity.xr.openxr";
            k_PathSeparator: &'static str = ";";
            k_WindowsApiLayersPath: &'static str = "WindowsLayers";
        }
        methods {
            inst fn GetApiLayersDir() -> __il::Gc<__il::Il2CppString>;
            inst fn GetBundleDir() -> __il::Gc<__il::Il2CppString>;
            inst fn GetSupportedArchitectures() -> __il::Gc<__il::Il2CppArray<crate::System::Runtime::InteropServices::Architecture>>;
            inst fn GetSupportedExtensions() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            ctor fn New();
            inst fn Setup(hookGetInstanceProcAddr: crate::System::IntPtr);
            inst fn Teardown(xrInstance: u64);
            inst fn _ctor() = ".ctor";
            inst fn get_callbackOrder() -> i32;
        }
    }
}
