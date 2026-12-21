use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRIOBuffer")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRIOBuffer", feature = "OVR+OpenVR+IVRIOBuffer")]
    struct IVRIOBuffer {
        fields {
            pub Open: __il::Gc<crate::OVR::OpenVR::IVRIOBuffer__Open>,
            pub Close: __il::Gc<crate::OVR::OpenVR::IVRIOBuffer__Close>,
            pub Read: __il::Gc<crate::OVR::OpenVR::IVRIOBuffer__Read>,
            pub Write: __il::Gc<crate::OVR::OpenVR::IVRIOBuffer__Write>,
            pub PropertyContainer: __il::Gc<crate::OVR::OpenVR::IVRIOBuffer__PropertyContainer>,
        }
        types {
            #[cfg(feature = "OVR+OpenVR+IVRIOBuffer+_Close")]
            pub _Close = crate::OVR::OpenVR::IVRIOBuffer__Close;
            #[cfg(feature = "OVR+OpenVR+IVRIOBuffer+_Open")]
            pub _Open = crate::OVR::OpenVR::IVRIOBuffer__Open;
            #[cfg(feature = "OVR+OpenVR+IVRIOBuffer+_PropertyContainer")]
            pub _PropertyContainer = crate::OVR::OpenVR::IVRIOBuffer__PropertyContainer;
            #[cfg(feature = "OVR+OpenVR+IVRIOBuffer+_Read")]
            pub _Read = crate::OVR::OpenVR::IVRIOBuffer__Read;
            #[cfg(feature = "OVR+OpenVR+IVRIOBuffer+_Write")]
            pub _Write = crate::OVR::OpenVR::IVRIOBuffer__Write;
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRIOBuffer+_Close")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRIOBuffer/_Close", feature = "OVR+OpenVR+IVRIOBuffer+_Close")]
    class IVRIOBuffer__Close: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulBuffer: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EIOBufferError;
            virtual(13) fn Invoke(ulBuffer: u64) -> crate::OVR::OpenVR::EIOBufferError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRIOBuffer+_Open")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRIOBuffer/_Open", feature = "OVR+OpenVR+IVRIOBuffer+_Open")]
    class IVRIOBuffer__Open: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(pchPath: __il::Gc<__il::Il2CppString>, mode: crate::OVR::OpenVR::EIOBufferMode, unElementSize: u32, unElements: u32, pulBuffer: __il::ByRefMut<u64>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(pulBuffer: __il::ByRefMut<u64>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EIOBufferError;
            virtual(13) fn Invoke(pchPath: __il::Gc<__il::Il2CppString>, mode: crate::OVR::OpenVR::EIOBufferMode, unElementSize: u32, unElements: u32, pulBuffer: __il::ByRefMut<u64>) -> crate::OVR::OpenVR::EIOBufferError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRIOBuffer+_PropertyContainer")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRIOBuffer/_PropertyContainer", feature = "OVR+OpenVR+IVRIOBuffer+_PropertyContainer")]
    class IVRIOBuffer__PropertyContainer: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulBuffer: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> u64;
            virtual(13) fn Invoke(ulBuffer: u64) -> u64;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRIOBuffer+_Read")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRIOBuffer/_Read", feature = "OVR+OpenVR+IVRIOBuffer+_Read")]
    class IVRIOBuffer__Read: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulBuffer: u64, pDst: crate::System::IntPtr, unBytes: u32, punRead: __il::ByRefMut<u32>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(punRead: __il::ByRefMut<u32>, result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EIOBufferError;
            virtual(13) fn Invoke(ulBuffer: u64, pDst: crate::System::IntPtr, unBytes: u32, punRead: __il::ByRefMut<u32>) -> crate::OVR::OpenVR::EIOBufferError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVR+OpenVR+IVRIOBuffer+_Write")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IVRIOBuffer/_Write", feature = "OVR+OpenVR+IVRIOBuffer+_Write")]
    class IVRIOBuffer__Write: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(ulBuffer: u64, pSrc: crate::System::IntPtr, unBytes: u32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> crate::OVR::OpenVR::EIOBufferError;
            virtual(13) fn Invoke(ulBuffer: u64, pSrc: crate::System::IntPtr, unBytes: u32) -> crate::OVR::OpenVR::EIOBufferError;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
