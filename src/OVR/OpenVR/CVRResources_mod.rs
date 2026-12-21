use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+CVRResources")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVRResources", feature = "OVR+OpenVR+CVRResources")]
    class CVRResources: __il::Il2CppObject {
        fields {
            pub FnTable: crate::OVR::OpenVR::IVRResources,
        }
        methods {
            inst fn GetResourceFullPath(pchResourceName: __il::Gc<__il::Il2CppString>, pchResourceTypeDirectory: __il::Gc<__il::Il2CppString>, pchPathBuffer: __il::Gc<crate::System::Text::StringBuilder>, unBufferLen: u32) -> u32;
            inst fn LoadSharedResource(pchResourceName: __il::Gc<__il::Il2CppString>, pchBuffer: __il::Gc<__il::Il2CppString>, unBufferLen: u32) -> u32;
            ctor fn New(pInterface: crate::System::IntPtr);
            inst fn _ctor(pInterface: crate::System::IntPtr) = ".ctor";
        }
    }
}
