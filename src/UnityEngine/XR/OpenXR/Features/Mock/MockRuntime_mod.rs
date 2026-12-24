use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Mock+MockRuntime")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Mock", "MockRuntime", feature = "UnityEngine+XR+OpenXR+Features+Mock+MockRuntime")]
    class MockRuntime: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature, fields_at = 0x69, marker = UnityObject {
        fields {
            pub ignoreValidationErrors: bool,
            pub MockFunctionInterceptor: __il::Gc<crate::System::Func_2<crate::System::IntPtr, crate::System::IntPtr>>,
        }
        consts {
            extLib: &'static str = "mock_api";
            featureId: &'static str = "com.unity.openxr.feature.mockruntime";
        }
        types {
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+Mock+MockRuntime+AfterFunctionDelegate")]
            pub AfterFunctionDelegate = crate::UnityEngine::XR::OpenXR::Features::Mock::MockRuntime_AfterFunctionDelegate;
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+Mock+MockRuntime+BeforeFunctionDelegate")]
            pub BeforeFunctionDelegate = crate::UnityEngine::XR::OpenXR::Features::Mock::MockRuntime_BeforeFunctionDelegate;
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+Mock+MockRuntime+ScriptEvent")]
            pub ScriptEvent = crate::UnityEngine::XR::OpenXR::Features::Mock::MockRuntime_ScriptEvent;
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+Mock+MockRuntime+ScriptEventDelegate")]
            pub ScriptEventDelegate = crate::UnityEngine::XR::OpenXR::Features::Mock::MockRuntime_ScriptEventDelegate;
        }
        methods {
            static fn ActivateSecondaryView(viewConfigurationType: crate::UnityEngine::XR::OpenXR::NativeTypes::XrViewConfigurationType, activate: bool);
            inst fn AddTestHookGetInstanceProcAddr(nativeFunctionHook: __il::Gc<crate::System::Func_2<crate::System::IntPtr, crate::System::IntPtr>>);
            static fn AfterFunctionCallback(function: __il::Gc<__il::Il2CppString>, result: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult);
            static fn BeforeFunctionCallback(function: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult;
            static fn CauseInstanceLoss();
            static fn CauseRecommendedResolutionChangedEvent();
            static fn CauseUserPresenceChange(hasUserPresent: bool);
            static fn ChangeRecommendedImageRectExtents(width: u32, height: u32);
            static fn ClearFunctionCallbacks();
            inst fn ClearTestHookGetInstanceProcAddr();
            static fn GetAfterFunctionCallback(function: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::XR::OpenXR::Features::Mock::MockRuntime_AfterFunctionDelegate>;
            static fn GetBeforeFunctionCallback(function: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::XR::OpenXR::Features::Mock::MockRuntime_BeforeFunctionDelegate>;
            static fn GetEndFrameStats(primaryLayerCount: __il::ByRefMut<i32>, secondaryLayerCount: __il::ByRefMut<i32>);
            static fn GetRegisteredAndroidThreadsCount() -> u64;
            static fn HookCreateInstance(func: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn Internal_GetRegisteredAndroidThreadsCount() -> u64;
            static fn Internal_GetSessionState() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrSessionState;
            static fn Internal_IsAndroidThreadTypeRegistered(threadType: u32) -> bool;
            static fn Internal_RegisterScriptEventCallback(callback: __il::Gc<crate::UnityEngine::XR::OpenXR::Features::Mock::MockRuntime_ScriptEventDelegate>) -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult;
            static fn Internal_TransitionToState(state: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSessionState, forceTransition: bool) -> bool;
            static fn IsAndroidThreadTypeRegistered(threadType: u32) -> bool;
            static fn MetaPerformanceMetrics_SeedCounterOnce_Float(xrPathString: __il::Gc<__il::Il2CppString>, value: f32, unit: u32);
            static fn MockRuntime_RegisterFunctionCallbacks(hookBefore: __il::Gc<crate::UnityEngine::XR::OpenXR::Features::Mock::MockRuntime_BeforeFunctionDelegate>, hookAfter: __il::Gc<crate::UnityEngine::XR::OpenXR::Features::Mock::MockRuntime_AfterFunctionDelegate>);
            ctor fn New();
            virtual(18) fn OnInstanceDestroy(instance: u64);
            static fn PerformanceSettings_CauseNotification(domain: crate::UnityEngine::XR::OpenXR::Features::Extensions::PerformanceSettings::PerformanceDomain, subDomain: crate::UnityEngine::XR::OpenXR::Features::Extensions::PerformanceSettings::PerformanceSubDomain, level: crate::UnityEngine::XR::OpenXR::Features::Extensions::PerformanceSettings::PerformanceNotificationLevel);
            static fn PerformanceSettings_GetPerformanceLevelHint(domain: crate::UnityEngine::XR::OpenXR::Features::Extensions::PerformanceSettings::PerformanceDomain) -> crate::UnityEngine::XR::OpenXR::Features::Extensions::PerformanceSettings::PerformanceLevelHint;
            static fn ReceiveScriptEvent(evt: crate::UnityEngine::XR::OpenXR::Features::Mock::MockRuntime_ScriptEvent, param: u64);
            static fn RequestExitSession();
            static fn ResetDefaults();
            static fn SetFunctionCallback_MockRuntime_AfterFunctionDelegate2(function: __il::Gc<__il::Il2CppString>, afterCallback: __il::Gc<crate::UnityEngine::XR::OpenXR::Features::Mock::MockRuntime_AfterFunctionDelegate>) = "SetFunctionCallback";
            static fn SetFunctionCallback_MockRuntime_BeforeFunctionDelegate1(function: __il::Gc<__il::Il2CppString>, beforeCallback: __il::Gc<crate::UnityEngine::XR::OpenXR::Features::Mock::MockRuntime_BeforeFunctionDelegate>) = "SetFunctionCallback";
            static fn SetFunctionCallback_MockRuntime_BeforeFunctionDelegate_MockRuntime_AfterFunctionDelegate0(function: __il::Gc<__il::Il2CppString>, beforeCallback: __il::Gc<crate::UnityEngine::XR::OpenXR::Features::Mock::MockRuntime_BeforeFunctionDelegate>, afterCallback: __il::Gc<crate::UnityEngine::XR::OpenXR::Features::Mock::MockRuntime_AfterFunctionDelegate>) = "SetFunctionCallback";
            static fn SetKeepFunctionCallbacks(value: bool);
            static fn SetReferenceSpaceBounds(referenceSpace: crate::UnityEngine::XR::OpenXR::NativeTypes::XrReferenceSpaceType, bounds: crate::UnityEngine::Vector2);
            static fn SetSpace_XrReferenceSpaceType0(referenceSpace: crate::UnityEngine::XR::OpenXR::NativeTypes::XrReferenceSpaceType, position: crate::UnityEngine::Vector3, orientation: crate::UnityEngine::Quaternion, locationFlags: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpaceLocationFlags) = "SetSpace";
            static fn SetSpace_u64_1(actionHandle: u64, position: crate::UnityEngine::Vector3, orientation: crate::UnityEngine::Quaternion, locationFlags: crate::UnityEngine::XR::OpenXR::NativeTypes::XrSpaceLocationFlags) = "SetSpace";
            static fn SetViewPose(viewConfigurationType: crate::UnityEngine::XR::OpenXR::NativeTypes::XrViewConfigurationType, viewIndex: i32, position: crate::UnityEngine::Vector3, orientation: crate::UnityEngine::Quaternion, fov: crate::UnityEngine::Vector4);
            static fn SetViewState(viewConfigurationType: crate::UnityEngine::XR::OpenXR::NativeTypes::XrViewConfigurationType, viewStateFlags: crate::UnityEngine::XR::OpenXR::NativeTypes::XrViewStateFlags);
            inst fn _ctor() = ".ctor";
            static fn add_onScriptEvent(value: __il::Gc<crate::UnityEngine::XR::OpenXR::Features::Mock::MockRuntime_ScriptEventDelegate>);
            static fn get_Instance() -> __il::Gc<crate::UnityEngine::XR::OpenXR::Features::Mock::MockRuntime>;
            static fn remove_onScriptEvent(value: __il::Gc<crate::UnityEngine::XR::OpenXR::Features::Mock::MockRuntime_ScriptEventDelegate>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Mock+MockRuntime+AfterFunctionDelegate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Mock", "MockRuntime/AfterFunctionDelegate", feature = "UnityEngine+XR+OpenXR+Features+Mock+MockRuntime+AfterFunctionDelegate")]
    class MockRuntime_AfterFunctionDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(functionName: __il::Gc<__il::Il2CppString>, result: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(functionName: __il::Gc<__il::Il2CppString>, result: crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Mock+MockRuntime+BeforeFunctionDelegate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Mock", "MockRuntime/BeforeFunctionDelegate", feature = "UnityEngine+XR+OpenXR+Features+Mock+MockRuntime+BeforeFunctionDelegate")]
    class MockRuntime_BeforeFunctionDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(functionName: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult;
            virtual(13) fn Invoke(functionName: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Mock+MockRuntime+ScriptEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Mock", "MockRuntime/ScriptEvent")]
    enum MockRuntime_ScriptEvent: i32 {
        EndFrame = 1i32,
        HapticImpulse = 2i32,
        HapticStop = 3i32,
        Unknown = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Mock+MockRuntime+ScriptEventDelegate")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Mock", "MockRuntime/ScriptEventDelegate", feature = "UnityEngine+XR+OpenXR+Features+Mock+MockRuntime+ScriptEventDelegate")]
    class MockRuntime_ScriptEventDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(evt: crate::UnityEngine::XR::OpenXR::Features::Mock::MockRuntime_ScriptEvent, param: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(evt: crate::UnityEngine::XR::OpenXR::Features::Mock::MockRuntime_ScriptEvent, param: u64);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
