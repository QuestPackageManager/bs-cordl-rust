use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+BinaryDataProvider")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "BinaryDataProvider", feature = "UnityEngine+ResourceManagement+ResourceProviders+BinaryDataProvider")]
    class BinaryDataProvider: crate::UnityEngine::ResourceManagement::ResourceProviders::ResourceProviderBase, fields_at = 0x1c {
        fields {
            pub _IgnoreFailures_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+ResourceManagement+ResourceProviders+BinaryDataProvider+InternalOp")]
            pub InternalOp = crate::UnityEngine::ResourceManagement::ResourceProviders::BinaryDataProvider_InternalOp;
        }
        methods {
            virtual(19) fn Convert(_cordl_type: __il::Gc<crate::System::Type>, data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            virtual(17) fn Provide(provideHandle: crate::UnityEngine::ResourceManagement::ResourceProviders::ProvideHandle);
            inst fn _ctor() = ".ctor";
            inst fn get_IgnoreFailures() -> bool;
            inst fn set_IgnoreFailures(value: bool);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+BinaryDataProvider+InternalOp"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "BinaryDataProvider/InternalOp", feature = "UnityEngine+ResourceManagement+ResourceProviders+BinaryDataProvider+InternalOp")]
    class BinaryDataProvider_InternalOp: __il::Il2CppObject {
        fields {
            pub m_Provider: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::BinaryDataProvider>,
            pub m_RequestOperation: __il::Gc<crate::UnityEngine::Networking::UnityWebRequestAsyncOperation>,
            pub m_RequestQueueOperation: __il::Gc<crate::UnityEngine::ResourceManagement::WebRequestQueueOperation>,
            pub m_PI: crate::UnityEngine::ResourceManagement::ResourceProviders::ProvideHandle,
            pub m_IgnoreFailures: bool,
            pub m_Complete: bool,
            pub m_Timeout: i32,
        }
        methods {
            inst fn CompleteOperation(data: __il::Gc<__il::Il2CppArray<u8>>, exception: __il::Gc<crate::System::Exception>);
            inst fn ConvertBytes(data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetPercentComplete() -> f32;
            ctor fn New();
            inst fn RequestOperation_completed(op: __il::Gc<crate::UnityEngine::AsyncOperation>);
            virtual(4) fn SendWebRequest(path: __il::Gc<__il::Il2CppString>);
            inst fn Start(provideHandle: crate::UnityEngine::ResourceManagement::ResourceProviders::ProvideHandle, rawProvider: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::BinaryDataProvider>);
            inst fn WaitForCompletionHandler() -> bool;
            inst fn _SendWebRequest_b__13_0(asyncOperation: __il::Gc<crate::UnityEngine::Networking::UnityWebRequestAsyncOperation>) = "<SendWebRequest>b__13_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
