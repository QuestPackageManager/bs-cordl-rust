use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRResources")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRResources", feature = "OVR+OpenVR+IVRResources")]
    struct IVRResources {
        fields {
            pub LoadSharedResource: __il::Gc<crate::OVR::OpenVR::IVRResources__LoadSharedResource>,
            pub GetResourceFullPath: __il::Gc<crate::OVR::OpenVR::IVRResources__GetResourceFullPath>,
        }
        types {
            #[cfg(feature = "OVR+OpenVR+IVRResources+_GetResourceFullPath")]
            pub _GetResourceFullPath = crate::OVR::OpenVR::IVRResources__GetResourceFullPath;
            #[cfg(feature = "OVR+OpenVR+IVRResources+_LoadSharedResource")]
            pub _LoadSharedResource = crate::OVR::OpenVR::IVRResources__LoadSharedResource;
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRResources+_GetResourceFullPath")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRResources/_GetResourceFullPath", feature = "OVR+OpenVR+IVRResources+_GetResourceFullPath")]
    class IVRResources__GetResourceFullPath: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchResourceName: __il::Gc<__il::Il2CppString>, pchResourceTypeDirectory: __il::Gc<__il::Il2CppString>, pchPathBuffer: __il::Gc<crate::System::Text::StringBuilder>, unBufferLen: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(pchResourceName: __il::Gc<__il::Il2CppString>, pchResourceTypeDirectory: __il::Gc<__il::Il2CppString>, pchPathBuffer: __il::Gc<crate::System::Text::StringBuilder>, unBufferLen: u32) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRResources+_LoadSharedResource")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRResources/_LoadSharedResource", feature = "OVR+OpenVR+IVRResources+_LoadSharedResource")]
    class IVRResources__LoadSharedResource: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchResourceName: __il::Gc<__il::Il2CppString>, pchBuffer: __il::Gc<__il::Il2CppString>, unBufferLen: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(pchResourceName: __il::Gc<__il::Il2CppString>, pchBuffer: __il::Gc<__il::Il2CppString>, unBufferLen: u32) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
