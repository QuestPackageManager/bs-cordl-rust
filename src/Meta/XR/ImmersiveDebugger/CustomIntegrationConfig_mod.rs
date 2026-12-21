use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+CustomIntegrationConfig")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "CustomIntegrationConfig", feature = "Meta+XR+ImmersiveDebugger+CustomIntegrationConfig")]
    class CustomIntegrationConfig: __il::Il2CppObject {
        types {
            #[cfg(feature = "Meta+XR+ImmersiveDebugger+CustomIntegrationConfig+GetCameraDelegate")]
            pub GetCameraDelegate = crate::Meta::XR::ImmersiveDebugger::CustomIntegrationConfig_GetCameraDelegate;
            #[cfg(feature = "Meta+XR+ImmersiveDebugger+CustomIntegrationConfig+GetLeftControllerTransformDelegate")]
            pub GetLeftControllerTransformDelegate = crate::Meta::XR::ImmersiveDebugger::CustomIntegrationConfig_GetLeftControllerTransformDelegate;
            #[cfg(feature = "Meta+XR+ImmersiveDebugger+CustomIntegrationConfig+GetRightControllerTransformDelegate")]
            pub GetRightControllerTransformDelegate = crate::Meta::XR::ImmersiveDebugger::CustomIntegrationConfig_GetRightControllerTransformDelegate;
        }
        methods {
            static fn ClearAllConfig(customConfig: __il::Gc<crate::Meta::XR::ImmersiveDebugger::ICustomIntegrationConfig>);
            static fn GetCamera() -> __il::Gc<crate::UnityEngine::Camera>;
            static fn SetupAllConfig(customConfig: __il::Gc<crate::Meta::XR::ImmersiveDebugger::ICustomIntegrationConfig>);
            static fn add_GetCameraHandler(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::CustomIntegrationConfig_GetCameraDelegate>);
            static fn remove_GetCameraHandler(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::CustomIntegrationConfig_GetCameraDelegate>);
        }
    }
}
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+CustomIntegrationConfig+GetCameraDelegate")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "CustomIntegrationConfig/GetCameraDelegate", feature = "Meta+XR+ImmersiveDebugger+CustomIntegrationConfig+GetCameraDelegate")]
    class CustomIntegrationConfig_GetCameraDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<crate::UnityEngine::Camera>;
            virtual(13) fn Invoke() -> __il::Gc<crate::UnityEngine::Camera>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Meta+XR+ImmersiveDebugger+CustomIntegrationConfig+GetLeftControllerTransformDelegate"
)]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "CustomIntegrationConfig/GetLeftControllerTransformDelegate", feature = "Meta+XR+ImmersiveDebugger+CustomIntegrationConfig+GetLeftControllerTransformDelegate")]
    class CustomIntegrationConfig_GetLeftControllerTransformDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<crate::UnityEngine::Transform>;
            virtual(13) fn Invoke() -> __il::Gc<crate::UnityEngine::Transform>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Meta+XR+ImmersiveDebugger+CustomIntegrationConfig+GetRightControllerTransformDelegate"
)]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "CustomIntegrationConfig/GetRightControllerTransformDelegate", feature = "Meta+XR+ImmersiveDebugger+CustomIntegrationConfig+GetRightControllerTransformDelegate")]
    class CustomIntegrationConfig_GetRightControllerTransformDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<crate::UnityEngine::Transform>;
            virtual(13) fn Invoke() -> __il::Gc<crate::UnityEngine::Transform>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
