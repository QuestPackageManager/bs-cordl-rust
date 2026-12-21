use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+CVRDriverManager")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVRDriverManager", feature = "OVR+OpenVR+CVRDriverManager")]
    class CVRDriverManager: __il::Il2CppObject {
        fields {
            pub FnTable: crate::OVR::OpenVR::IVRDriverManager,
        }
        methods {
            inst fn GetDriverCount() -> u32;
            inst fn GetDriverHandle(pchDriverName: __il::Gc<__il::Il2CppString>) -> u64;
            inst fn GetDriverName(nDriver: u32, pchValue: __il::Gc<crate::System::Text::StringBuilder>, unBufferSize: u32) -> u32;
            ctor fn New(pInterface: crate::System::IntPtr);
            inst fn _ctor(pInterface: crate::System::IntPtr) = ".ctor";
        }
    }
}
