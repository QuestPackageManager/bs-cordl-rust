use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+CVRExtendedDisplay")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVRExtendedDisplay", feature = "OVR+OpenVR+CVRExtendedDisplay")]
    class CVRExtendedDisplay: __il::Il2CppObject {
        fields {
            pub FnTable: crate::OVR::OpenVR::IVRExtendedDisplay,
        }
        methods {
            inst fn GetDXGIOutputInfo(pnAdapterIndex: __il::ByRefMut<i32>, pnAdapterOutputIndex: __il::ByRefMut<i32>);
            inst fn GetEyeOutputViewport(eEye: crate::OVR::OpenVR::EVREye, pnX: __il::ByRefMut<u32>, pnY: __il::ByRefMut<u32>, pnWidth: __il::ByRefMut<u32>, pnHeight: __il::ByRefMut<u32>);
            inst fn GetWindowBounds(pnX: __il::ByRefMut<i32>, pnY: __il::ByRefMut<i32>, pnWidth: __il::ByRefMut<u32>, pnHeight: __il::ByRefMut<u32>);
            ctor fn New(pInterface: crate::System::IntPtr);
            inst fn _ctor(pInterface: crate::System::IntPtr) = ".ctor";
        }
    }
}
