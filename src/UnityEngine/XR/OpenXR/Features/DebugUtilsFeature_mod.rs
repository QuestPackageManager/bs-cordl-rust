use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+DebugUtilsFeature")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features", "DebugUtilsFeature", feature = "UnityEngine+XR+OpenXR+Features+DebugUtilsFeature")]
    class DebugUtilsFeature: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature, marker = UnityObject {
        fields {
            pub callback: __il::Gc<crate::UnityEngine::XR::OpenXR::Features::DebugUtilsFeature_DebugCallbackDelegate>,
            pub m_MessageSeverity: crate::UnityEngine::XR::OpenXR::Features::DebugUtilsFeature_MessageSeverity,
            pub m_MessageType: crate::UnityEngine::XR::OpenXR::Features::DebugUtilsFeature_MessageType,
        }
        consts {
            featureId: &'static str = "com.unity.openxr.feature.debugutils";
            k_AllMessageSeverities: i32 = 4369i32;
            k_AllMessageTypes: i32 = 15i32;
            k_DebugLogPrefix: &'static str = "[Debug Utils] ";
        }
        types {
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+DebugUtilsFeature+DebugCallbackDelegate")]
            pub DebugCallbackDelegate = crate::UnityEngine::XR::OpenXR::Features::DebugUtilsFeature_DebugCallbackDelegate;
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+DebugUtilsFeature+MessageSeverity")]
            pub MessageSeverity = crate::UnityEngine::XR::OpenXR::Features::DebugUtilsFeature_MessageSeverity;
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+DebugUtilsFeature+MessageType")]
            pub MessageType = crate::UnityEngine::XR::OpenXR::Features::DebugUtilsFeature_MessageType;
        }
        methods {
            static fn DebugCallback(msg: __il::Gc<__il::Il2CppString>);
            static fn DebugUtilsSetCallback(callback: __il::Gc<crate::UnityEngine::XR::OpenXR::Features::DebugUtilsFeature_DebugCallbackDelegate>);
            static fn DebugUtilsSetConfig(messageSeverity: u64, messageType: u64) -> bool;
            virtual(4) fn HookGetInstanceProcAddr(hookGetInstanceProcAddr: crate::System::IntPtr) -> crate::System::IntPtr;
            ctor fn New();
            virtual(9) fn OnInstanceCreate(xrInstance: u64) -> bool;
            virtual(18) fn OnInstanceDestroy(xrInstance: u64);
            inst fn SetCallback(callbackDelegate: __il::Gc<crate::UnityEngine::XR::OpenXR::Features::DebugUtilsFeature_DebugCallbackDelegate>);
            inst fn SetConfig(messageSeverity: crate::UnityEngine::XR::OpenXR::Features::DebugUtilsFeature_MessageSeverity, messageType: crate::UnityEngine::XR::OpenXR::Features::DebugUtilsFeature_MessageType) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_messageSeverity() -> crate::UnityEngine::XR::OpenXR::Features::DebugUtilsFeature_MessageSeverity;
            inst fn get_messageType() -> crate::UnityEngine::XR::OpenXR::Features::DebugUtilsFeature_MessageType;
            inst fn set_messageSeverity(value: crate::UnityEngine::XR::OpenXR::Features::DebugUtilsFeature_MessageSeverity);
            inst fn set_messageType(value: crate::UnityEngine::XR::OpenXR::Features::DebugUtilsFeature_MessageType);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+DebugUtilsFeature+DebugCallbackDelegate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features", "DebugUtilsFeature/DebugCallbackDelegate", feature = "UnityEngine+XR+OpenXR+Features+DebugUtilsFeature+DebugCallbackDelegate")]
    class DebugUtilsFeature_DebugCallbackDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(message: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(message: __il::Gc<__il::Il2CppString>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+DebugUtilsFeature+MessageSeverity")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features", "DebugUtilsFeature/MessageSeverity")]
    enum DebugUtilsFeature_MessageSeverity: i32 {
        Verbose = 1i32,
        Info = 16i32,
        Warning = 256i32,
        Error = 4096i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+DebugUtilsFeature+MessageType")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features", "DebugUtilsFeature/MessageType")]
    enum DebugUtilsFeature_MessageType: i32 {
        General = 1i32,
        Validation = 2i32,
        Performance = 4i32,
        Conformance = 8i32,
    }
}
