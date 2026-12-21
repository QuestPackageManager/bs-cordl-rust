use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Networking+CertificateHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking", "CertificateHandler", feature = "UnityEngine+Networking+CertificateHandler")]
    class CertificateHandler: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Ptr: crate::System::IntPtr,
        }
        types {
            #[cfg(feature = "UnityEngine+Networking+CertificateHandler+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::Networking::CertificateHandler_BindingsMarshaller;
        }
        methods {
            static fn Create(obj: __il::Gc<crate::UnityEngine::Networking::CertificateHandler>) -> crate::System::IntPtr;
            inst fn Dispose();
            virtual(1) fn Finalize();
            ctor fn New();
            inst fn ReleaseFromScripting();
            static fn ReleaseFromScripting_Injected(_unity_self: crate::System::IntPtr);
            virtual(5) fn ValidateCertificate(certificateData: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn ValidateCertificateNative(certificateData: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Networking+CertificateHandler+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking", "CertificateHandler/BindingsMarshaller", feature = "UnityEngine+Networking+CertificateHandler+BindingsMarshaller")]
    class CertificateHandler_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(handler: __il::Gc<crate::UnityEngine::Networking::CertificateHandler>) -> crate::System::IntPtr;
        }
    }
}
