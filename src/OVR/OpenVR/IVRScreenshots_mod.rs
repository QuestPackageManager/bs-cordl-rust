use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRScreenshots")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRScreenshots", feature = "OVR+OpenVR+IVRScreenshots")]
    struct IVRScreenshots {
        fields {
            pub RequestScreenshot: __il::Gc<crate::OVR::OpenVR::IVRScreenshots__RequestScreenshot>,
            pub HookScreenshot: __il::Gc<crate::OVR::OpenVR::IVRScreenshots__HookScreenshot>,
            pub GetScreenshotPropertyType: __il::Gc<crate::OVR::OpenVR::IVRScreenshots__GetScreenshotPropertyType>,
            pub GetScreenshotPropertyFilename: __il::Gc<crate::OVR::OpenVR::IVRScreenshots__GetScreenshotPropertyFilename>,
            pub UpdateScreenshotProgress: __il::Gc<crate::OVR::OpenVR::IVRScreenshots__UpdateScreenshotProgress>,
            pub TakeStereoScreenshot: __il::Gc<crate::OVR::OpenVR::IVRScreenshots__TakeStereoScreenshot>,
            pub SubmitScreenshot: __il::Gc<crate::OVR::OpenVR::IVRScreenshots__SubmitScreenshot>,
        }
        types {
            #[cfg(feature = "OVR+OpenVR+IVRScreenshots+_GetScreenshotPropertyFilename")]
            pub _GetScreenshotPropertyFilename = crate::OVR::OpenVR::IVRScreenshots__GetScreenshotPropertyFilename;
            #[cfg(feature = "OVR+OpenVR+IVRScreenshots+_GetScreenshotPropertyType")]
            pub _GetScreenshotPropertyType = crate::OVR::OpenVR::IVRScreenshots__GetScreenshotPropertyType;
            #[cfg(feature = "OVR+OpenVR+IVRScreenshots+_HookScreenshot")]
            pub _HookScreenshot = crate::OVR::OpenVR::IVRScreenshots__HookScreenshot;
            #[cfg(feature = "OVR+OpenVR+IVRScreenshots+_RequestScreenshot")]
            pub _RequestScreenshot = crate::OVR::OpenVR::IVRScreenshots__RequestScreenshot;
            #[cfg(feature = "OVR+OpenVR+IVRScreenshots+_SubmitScreenshot")]
            pub _SubmitScreenshot = crate::OVR::OpenVR::IVRScreenshots__SubmitScreenshot;
            #[cfg(feature = "OVR+OpenVR+IVRScreenshots+_TakeStereoScreenshot")]
            pub _TakeStereoScreenshot = crate::OVR::OpenVR::IVRScreenshots__TakeStereoScreenshot;
            #[cfg(feature = "OVR+OpenVR+IVRScreenshots+_UpdateScreenshotProgress")]
            pub _UpdateScreenshotProgress = crate::OVR::OpenVR::IVRScreenshots__UpdateScreenshotProgress;
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRScreenshots+_GetScreenshotPropertyFilename")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRScreenshots/_GetScreenshotPropertyFilename", feature = "OVR+OpenVR+IVRScreenshots+_GetScreenshotPropertyFilename")]
    class IVRScreenshots__GetScreenshotPropertyFilename: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(screenshotHandle: u32, filenameType: crate::OVR::OpenVR::EVRScreenshotPropertyFilenames, pchFilename: __il::Gc<crate::System::Text::StringBuilder>, cchFilename: u32, pError: __il::ByRefMut<crate::OVR::OpenVR::EVRScreenshotError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pError: __il::ByRefMut<crate::OVR::OpenVR::EVRScreenshotError>, result: __il::Gc<crate::System::IAsyncResult>) -> u32;
            virtual(13) fn Invoke(screenshotHandle: u32, filenameType: crate::OVR::OpenVR::EVRScreenshotPropertyFilenames, pchFilename: __il::Gc<crate::System::Text::StringBuilder>, cchFilename: u32, pError: __il::ByRefMut<crate::OVR::OpenVR::EVRScreenshotError>) -> u32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRScreenshots+_GetScreenshotPropertyType")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRScreenshots/_GetScreenshotPropertyType", feature = "OVR+OpenVR+IVRScreenshots+_GetScreenshotPropertyType")]
    class IVRScreenshots__GetScreenshotPropertyType: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(screenshotHandle: u32, pError: __il::ByRefMut<crate::OVR::OpenVR::EVRScreenshotError>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pError: __il::ByRefMut<crate::OVR::OpenVR::EVRScreenshotError>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRScreenshotType;
            virtual(13) fn Invoke(screenshotHandle: u32, pError: __il::ByRefMut<crate::OVR::OpenVR::EVRScreenshotError>) -> crate::OVR::OpenVR::EVRScreenshotType;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRScreenshots+_HookScreenshot")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRScreenshots/_HookScreenshot", feature = "OVR+OpenVR+IVRScreenshots+_HookScreenshot")]
    class IVRScreenshots__HookScreenshot: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pSupportedTypes: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::EVRScreenshotType>>, numTypes: i32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRScreenshotError;
            virtual(13) fn Invoke(pSupportedTypes: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::EVRScreenshotType>>, numTypes: i32) -> crate::OVR::OpenVR::EVRScreenshotError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRScreenshots+_RequestScreenshot")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRScreenshots/_RequestScreenshot", feature = "OVR+OpenVR+IVRScreenshots+_RequestScreenshot")]
    class IVRScreenshots__RequestScreenshot: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pOutScreenshotHandle: __il::ByRefMut<u32>, _cordl_type: crate::OVR::OpenVR::EVRScreenshotType, pchPreviewFilename: __il::Gc<__il::Il2CppString>, pchVRFilename: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pOutScreenshotHandle: __il::ByRefMut<u32>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRScreenshotError;
            virtual(13) fn Invoke(pOutScreenshotHandle: __il::ByRefMut<u32>, _cordl_type: crate::OVR::OpenVR::EVRScreenshotType, pchPreviewFilename: __il::Gc<__il::Il2CppString>, pchVRFilename: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVRScreenshotError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRScreenshots+_SubmitScreenshot")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRScreenshots/_SubmitScreenshot", feature = "OVR+OpenVR+IVRScreenshots+_SubmitScreenshot")]
    class IVRScreenshots__SubmitScreenshot: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(screenshotHandle: u32, _cordl_type: crate::OVR::OpenVR::EVRScreenshotType, pchSourcePreviewFilename: __il::Gc<__il::Il2CppString>, pchSourceVRFilename: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRScreenshotError;
            virtual(13) fn Invoke(screenshotHandle: u32, _cordl_type: crate::OVR::OpenVR::EVRScreenshotType, pchSourcePreviewFilename: __il::Gc<__il::Il2CppString>, pchSourceVRFilename: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVRScreenshotError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRScreenshots+_TakeStereoScreenshot")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRScreenshots/_TakeStereoScreenshot", feature = "OVR+OpenVR+IVRScreenshots+_TakeStereoScreenshot")]
    class IVRScreenshots__TakeStereoScreenshot: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pOutScreenshotHandle: __il::ByRefMut<u32>, pchPreviewFilename: __il::Gc<__il::Il2CppString>, pchVRFilename: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pOutScreenshotHandle: __il::ByRefMut<u32>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRScreenshotError;
            virtual(13) fn Invoke(pOutScreenshotHandle: __il::ByRefMut<u32>, pchPreviewFilename: __il::Gc<__il::Il2CppString>, pchVRFilename: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVRScreenshotError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRScreenshots+_UpdateScreenshotProgress")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRScreenshots/_UpdateScreenshotProgress", feature = "OVR+OpenVR+IVRScreenshots+_UpdateScreenshotProgress")]
    class IVRScreenshots__UpdateScreenshotProgress: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(screenshotHandle: u32, flProgress: f32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EVRScreenshotError;
            virtual(13) fn Invoke(screenshotHandle: u32, flProgress: f32) -> crate::OVR::OpenVR::EVRScreenshotError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
