use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CameraCaptureBridge")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CameraCaptureBridge", feature = "UnityEngine+Rendering+CameraCaptureBridge")]
    class CameraCaptureBridge: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Rendering+CameraCaptureBridge+CameraEntry")]
            pub CameraEntry = crate::UnityEngine::Rendering::CameraCaptureBridge_CameraEntry;
        }
        methods {
            static fn AddCaptureAction(camera: __il::Gc<crate::UnityEngine::Camera>, action: __il::Gc<crate::System::Action_2<crate::UnityEngine::Rendering::RenderTargetIdentifier, __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>>>);
            static fn GetCachedCaptureActionsEnumerator(camera: __il::Gc<crate::UnityEngine::Camera>) -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::System::Action_2<crate::UnityEngine::Rendering::RenderTargetIdentifier, __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>>>>>;
            static fn GetCaptureActions(camera: __il::Gc<crate::UnityEngine::Camera>) -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::System::Action_2<crate::UnityEngine::Rendering::RenderTargetIdentifier, __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>>>>>;
            static fn RemoveCaptureAction(camera: __il::Gc<crate::UnityEngine::Camera>, action: __il::Gc<crate::System::Action_2<crate::UnityEngine::Rendering::RenderTargetIdentifier, __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>>>);
            static fn get_enabled() -> bool;
            static fn set_enabled(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CameraCaptureBridge+CameraEntry")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CameraCaptureBridge/CameraEntry", feature = "UnityEngine+Rendering+CameraCaptureBridge+CameraEntry")]
    class CameraCaptureBridge_CameraEntry: __il::Il2CppObject {
        fields {
            pub actions: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::System::Action_2<crate::UnityEngine::Rendering::RenderTargetIdentifier, __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>>>>>,
            pub cachedEnumerator: __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::System::Action_2<crate::UnityEngine::Rendering::RenderTargetIdentifier, __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>>>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
