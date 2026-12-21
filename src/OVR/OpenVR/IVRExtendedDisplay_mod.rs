use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRExtendedDisplay")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRExtendedDisplay", feature = "OVR+OpenVR+IVRExtendedDisplay")]
    struct IVRExtendedDisplay {
        fields {
            pub GetWindowBounds: __il::Gc<crate::OVR::OpenVR::IVRExtendedDisplay__GetWindowBounds>,
            pub GetEyeOutputViewport: __il::Gc<crate::OVR::OpenVR::IVRExtendedDisplay__GetEyeOutputViewport>,
            pub GetDXGIOutputInfo: __il::Gc<crate::OVR::OpenVR::IVRExtendedDisplay__GetDXGIOutputInfo>,
        }
        types {
            #[cfg(feature = "OVR+OpenVR+IVRExtendedDisplay+_GetDXGIOutputInfo")]
            pub _GetDXGIOutputInfo = crate::OVR::OpenVR::IVRExtendedDisplay__GetDXGIOutputInfo;
            #[cfg(feature = "OVR+OpenVR+IVRExtendedDisplay+_GetEyeOutputViewport")]
            pub _GetEyeOutputViewport = crate::OVR::OpenVR::IVRExtendedDisplay__GetEyeOutputViewport;
            #[cfg(feature = "OVR+OpenVR+IVRExtendedDisplay+_GetWindowBounds")]
            pub _GetWindowBounds = crate::OVR::OpenVR::IVRExtendedDisplay__GetWindowBounds;
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRExtendedDisplay+_GetDXGIOutputInfo")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRExtendedDisplay/_GetDXGIOutputInfo", feature = "OVR+OpenVR+IVRExtendedDisplay+_GetDXGIOutputInfo")]
    class IVRExtendedDisplay__GetDXGIOutputInfo: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pnAdapterIndex: __il::ByRefMut<i32>, pnAdapterOutputIndex: __il::ByRefMut<i32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pnAdapterIndex: __il::ByRefMut<i32>, pnAdapterOutputIndex: __il::ByRefMut<i32>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(pnAdapterIndex: __il::ByRefMut<i32>, pnAdapterOutputIndex: __il::ByRefMut<i32>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRExtendedDisplay+_GetEyeOutputViewport")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRExtendedDisplay/_GetEyeOutputViewport", feature = "OVR+OpenVR+IVRExtendedDisplay+_GetEyeOutputViewport")]
    class IVRExtendedDisplay__GetEyeOutputViewport: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(eEye: crate::OVR::OpenVR::EVREye, pnX: __il::ByRefMut<u32>, pnY: __il::ByRefMut<u32>, pnWidth: __il::ByRefMut<u32>, pnHeight: __il::ByRefMut<u32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pnX: __il::ByRefMut<u32>, pnY: __il::ByRefMut<u32>, pnWidth: __il::ByRefMut<u32>, pnHeight: __il::ByRefMut<u32>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(eEye: crate::OVR::OpenVR::EVREye, pnX: __il::ByRefMut<u32>, pnY: __il::ByRefMut<u32>, pnWidth: __il::ByRefMut<u32>, pnHeight: __il::ByRefMut<u32>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRExtendedDisplay+_GetWindowBounds")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRExtendedDisplay/_GetWindowBounds", feature = "OVR+OpenVR+IVRExtendedDisplay+_GetWindowBounds")]
    class IVRExtendedDisplay__GetWindowBounds: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pnX: __il::ByRefMut<i32>, pnY: __il::ByRefMut<i32>, pnWidth: __il::ByRefMut<u32>, pnHeight: __il::ByRefMut<u32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pnX: __il::ByRefMut<i32>, pnY: __il::ByRefMut<i32>, pnWidth: __il::ByRefMut<u32>, pnHeight: __il::ByRefMut<u32>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(pnX: __il::ByRefMut<i32>, pnY: __il::ByRefMut<i32>, pnWidth: __il::ByRefMut<u32>, pnHeight: __il::ByRefMut<u32>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
