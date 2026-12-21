use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+CVRScreenshots")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVRScreenshots", feature = "OVR+OpenVR+CVRScreenshots")]
    class CVRScreenshots: __il::Il2CppObject {
        fields {
            pub FnTable: crate::OVR::OpenVR::IVRScreenshots,
        }
        methods {
            inst fn GetScreenshotPropertyFilename(screenshotHandle: u32, filenameType: crate::OVR::OpenVR::EVRScreenshotPropertyFilenames, pchFilename: __il::Gc<crate::System::Text::StringBuilder>, cchFilename: u32, pError: __il::ByRefMut<crate::OVR::OpenVR::EVRScreenshotError>) -> u32;
            inst fn GetScreenshotPropertyType(screenshotHandle: u32, pError: __il::ByRefMut<crate::OVR::OpenVR::EVRScreenshotError>) -> crate::OVR::OpenVR::EVRScreenshotType;
            inst fn HookScreenshot(pSupportedTypes: __il::Gc<__il::Il2CppArray<crate::OVR::OpenVR::EVRScreenshotType>>) -> crate::OVR::OpenVR::EVRScreenshotError;
            ctor fn New(pInterface: crate::System::IntPtr);
            inst fn RequestScreenshot(pOutScreenshotHandle: __il::ByRefMut<u32>, _cordl_type: crate::OVR::OpenVR::EVRScreenshotType, pchPreviewFilename: __il::Gc<__il::Il2CppString>, pchVRFilename: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVRScreenshotError;
            inst fn SubmitScreenshot(screenshotHandle: u32, _cordl_type: crate::OVR::OpenVR::EVRScreenshotType, pchSourcePreviewFilename: __il::Gc<__il::Il2CppString>, pchSourceVRFilename: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVRScreenshotError;
            inst fn TakeStereoScreenshot(pOutScreenshotHandle: __il::ByRefMut<u32>, pchPreviewFilename: __il::Gc<__il::Il2CppString>, pchVRFilename: __il::Gc<__il::Il2CppString>) -> crate::OVR::OpenVR::EVRScreenshotError;
            inst fn UpdateScreenshotProgress(screenshotHandle: u32, flProgress: f32) -> crate::OVR::OpenVR::EVRScreenshotError;
            inst fn _ctor(pInterface: crate::System::IntPtr) = ".ctor";
        }
    }
}
