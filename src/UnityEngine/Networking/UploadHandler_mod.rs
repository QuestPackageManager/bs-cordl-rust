use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Networking+UploadHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking", "UploadHandler", feature = "UnityEngine+Networking+UploadHandler")]
    class UploadHandler: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Ptr: crate::System::IntPtr,
        }
        types {
            #[cfg(feature = "UnityEngine+Networking+UploadHandler+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::Networking::UploadHandler_BindingsMarshaller;
        }
        methods {
            virtual(5) fn Dispose();
            virtual(1) fn Finalize();
            ctor fn New();
            inst fn ReleaseFromScripting();
            static fn ReleaseFromScripting_Injected(_unity_self: crate::System::IntPtr);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Networking+UploadHandler+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking", "UploadHandler/BindingsMarshaller", feature = "UnityEngine+Networking+UploadHandler+BindingsMarshaller")]
    class UploadHandler_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(uploadHandler: __il::Gc<crate::UnityEngine::Networking::UploadHandler>) -> crate::System::IntPtr;
        }
    }
}
