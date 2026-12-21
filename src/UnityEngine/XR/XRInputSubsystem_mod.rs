use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+XRInputSubsystem")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "XRInputSubsystem", feature = "UnityEngine+XR+XRInputSubsystem")]
    class XRInputSubsystem: crate::UnityEngine::IntegratedSubsystem_1<__il::Gc<__il::Il2CppObject>> {
        fields {
            pub trackingOriginUpdated: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::XR::XRInputSubsystem>>>,
            pub boundaryChanged: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::XR::XRInputSubsystem>>>,
            pub m_DeviceIdsCache: __il::Gc<crate::System::Collections::Generic::List_1<u64>>,
        }
        types {
            #[cfg(feature = "UnityEngine+XR+XRInputSubsystem+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::XR::XRInputSubsystem_BindingsMarshaller;
        }
        methods {
            static fn InvokeBoundaryChangedEvent(internalPtr: crate::System::IntPtr);
            static fn InvokeTrackingOriginUpdatedEvent(internalPtr: crate::System::IntPtr);
            ctor fn New();
            inst fn TryRecenter() -> bool;
            static fn TryRecenter_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn TrySetTrackingOriginMode(origin: crate::UnityEngine::XR::TrackingOriginModeFlags) -> bool;
            static fn TrySetTrackingOriginMode_Injected(_unity_self: crate::System::IntPtr, origin: crate::UnityEngine::XR::TrackingOriginModeFlags) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn add_boundaryChanged(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::XR::XRInputSubsystem>>>);
            inst fn add_trackingOriginUpdated(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::XR::XRInputSubsystem>>>);
            inst fn remove_boundaryChanged(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::XR::XRInputSubsystem>>>);
            inst fn remove_trackingOriginUpdated(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::XR::XRInputSubsystem>>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+XRInputSubsystem+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "XRInputSubsystem/BindingsMarshaller", feature = "UnityEngine+XR+XRInputSubsystem+BindingsMarshaller")]
    class XRInputSubsystem_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(xrInputSubsystem: __il::Gc<crate::UnityEngine::XR::XRInputSubsystem>) -> crate::System::IntPtr;
        }
    }
}
