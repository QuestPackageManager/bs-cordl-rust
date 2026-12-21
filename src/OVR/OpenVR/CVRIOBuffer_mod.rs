use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+CVRIOBuffer")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "CVRIOBuffer", feature = "OVR+OpenVR+CVRIOBuffer")]
    class CVRIOBuffer: __il::Il2CppObject {
        fields {
            pub FnTable: crate::OVR::OpenVR::IVRIOBuffer,
        }
        methods {
            inst fn Close(ulBuffer: u64) -> crate::OVR::OpenVR::EIOBufferError;
            ctor fn New(pInterface: crate::System::IntPtr);
            inst fn Open(pchPath: __il::Gc<__il::Il2CppString>, mode: crate::OVR::OpenVR::EIOBufferMode, unElementSize: u32, unElements: u32, pulBuffer: __il::ByRefMut<u64>) -> crate::OVR::OpenVR::EIOBufferError;
            inst fn PropertyContainer(ulBuffer: u64) -> u64;
            inst fn Read(ulBuffer: u64, pDst: crate::System::IntPtr, unBytes: u32, punRead: __il::ByRefMut<u32>) -> crate::OVR::OpenVR::EIOBufferError;
            inst fn Write(ulBuffer: u64, pSrc: crate::System::IntPtr, unBytes: u32) -> crate::OVR::OpenVR::EIOBufferError;
            inst fn _ctor(pInterface: crate::System::IntPtr) = ".ctor";
        }
    }
}
