use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Networking+UnityWebRequestAsyncOperation")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking", "UnityWebRequestAsyncOperation", feature = "UnityEngine+Networking+UnityWebRequestAsyncOperation")]
    class UnityWebRequestAsyncOperation: crate::UnityEngine::AsyncOperation {
        fields {
            pub _webRequest_k__BackingField: __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>,
        }
        types {
            #[cfg(feature = "UnityEngine+Networking+UnityWebRequestAsyncOperation+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::Networking::UnityWebRequestAsyncOperation_BindingsMarshaller;
        }
        methods {
            ctor fn New(ptr: crate::System::IntPtr);
            inst fn _ctor(ptr: crate::System::IntPtr) = ".ctor";
            inst fn get_webRequest() -> __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>;
            inst fn set_webRequest(value: __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Networking+UnityWebRequestAsyncOperation+BindingsMarshaller"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Networking", "UnityWebRequestAsyncOperation/BindingsMarshaller", feature = "UnityEngine+Networking+UnityWebRequestAsyncOperation+BindingsMarshaller")]
    class UnityWebRequestAsyncOperation_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToManaged(ptr: crate::System::IntPtr) -> __il::Gc<crate::UnityEngine::Networking::UnityWebRequestAsyncOperation>;
        }
    }
}
