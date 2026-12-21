use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRDriverManager")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRDriverManager", feature = "OVR+OpenVR+IVRDriverManager")]
    struct IVRDriverManager {
        fields {
            pub GetDriverCount: __il::Gc<crate::OVR::OpenVR::IVRDriverManager__GetDriverCount>,
            pub GetDriverName: __il::Gc<crate::OVR::OpenVR::IVRDriverManager__GetDriverName>,
            pub GetDriverHandle: __il::Gc<crate::OVR::OpenVR::IVRDriverManager__GetDriverHandle>,
        }
        types {
            #[cfg(feature = "OVR+OpenVR+IVRDriverManager+_GetDriverCount")]
            pub _GetDriverCount = crate::OVR::OpenVR::IVRDriverManager__GetDriverCount;
            #[cfg(feature = "OVR+OpenVR+IVRDriverManager+_GetDriverHandle")]
            pub _GetDriverHandle = crate::OVR::OpenVR::IVRDriverManager__GetDriverHandle;
            #[cfg(feature = "OVR+OpenVR+IVRDriverManager+_GetDriverName")]
            pub _GetDriverName = crate::OVR::OpenVR::IVRDriverManager__GetDriverName;
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRDriverManager+_GetDriverCount")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRDriverManager/_GetDriverCount", feature = "OVR+OpenVR+IVRDriverManager+_GetDriverCount")]
    class IVRDriverManager__GetDriverCount: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke() -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRDriverManager+_GetDriverHandle")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRDriverManager/_GetDriverHandle", feature = "OVR+OpenVR+IVRDriverManager+_GetDriverHandle")]
    class IVRDriverManager__GetDriverHandle: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchDriverName: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u64;
            virtual(13) fn Invoke(pchDriverName: __il::Gc<__il::Il2CppString>) -> u64;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRDriverManager+_GetDriverName")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRDriverManager/_GetDriverName", feature = "OVR+OpenVR+IVRDriverManager+_GetDriverName")]
    class IVRDriverManager__GetDriverName: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(nDriver: u32, pchValue: __il::Gc<crate::System::Text::StringBuilder>, unBufferSize: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(nDriver: u32, pchValue: __il::Gc<crate::System::Text::StringBuilder>, unBufferSize: u32) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
