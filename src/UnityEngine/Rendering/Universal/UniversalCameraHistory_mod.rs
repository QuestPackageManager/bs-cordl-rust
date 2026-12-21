use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalCameraHistory")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalCameraHistory", feature = "UnityEngine+Rendering+Universal+UniversalCameraHistory")]
    class UniversalCameraHistory: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
            crate::UnityEngine::Rendering::ICameraHistoryReadAccess,
            crate::UnityEngine::Rendering::ICameraHistoryWriteAccess,
            crate::UnityEngine::Rendering::IPerFrameHistoryAccessTracker,
        }
        fields {
            pub m_Items: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::Universal::UniversalCameraHistory_Item>>,
            pub m_Version: i32,
            pub m_HistoryTextures: __il::Gc<crate::UnityEngine::Rendering::BufferedRTHandleSystem>,
            pub OnGatherHistoryRequests: __il::Gc<crate::UnityEngine::Rendering::ICameraHistoryReadAccess_HistoryRequestDelegate>,
        }
        consts {
            k_ValidVersionCount: i32 = 2i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+UniversalCameraHistory+Item")]
            pub Item = crate::UnityEngine::Rendering::Universal::UniversalCameraHistory_Item;
            #[cfg(feature = "UnityEngine+Rendering+Universal+UniversalCameraHistory+TypeId_1")]
            pub TypeId_1<T> = crate::UnityEngine::Rendering::Universal::UniversalCameraHistory_TypeId_1<T>;
        }
        methods {
            inst fn Dispose();
            inst fn GatherHistoryRequests();
            inst fn GetHistoryForRead<Type>() -> Type;
            inst fn GetHistoryForWrite<Type>() -> Type;
            inst fn IsAccessRequested<Type>() -> bool;
            inst fn IsValid(i: i32) -> bool;
            inst fn IsValidRequest(i: i32) -> bool;
            inst fn IsWritten<Type>() -> bool;
            ctor fn New();
            inst fn ReleaseUnusedHistory();
            inst fn RequestAccess<Type>();
            inst fn SwapAndSetReferenceSize(cameraWidth: i32, cameraHeight: i32);
            inst fn _ctor() = ".ctor";
            inst fn add_OnGatherHistoryRequests(value: __il::Gc<crate::UnityEngine::Rendering::ICameraHistoryReadAccess_HistoryRequestDelegate>);
            inst fn remove_OnGatherHistoryRequests(value: __il::Gc<crate::UnityEngine::Rendering::ICameraHistoryReadAccess_HistoryRequestDelegate>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalCameraHistory+Item")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalCameraHistory/Item", feature = "UnityEngine+Rendering+Universal+UniversalCameraHistory+Item")]
    struct UniversalCameraHistory_Item {
        fields {
            pub storage: __il::Gc<crate::UnityEngine::Rendering::ContextItem>,
            pub requestVersion: i32,
            pub writeVersion: i32,
        }
        methods {
            inst fn Reset();
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalCameraHistory+TypeId_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalCameraHistory/TypeId`1", feature = "UnityEngine+Rendering+Universal+UniversalCameraHistory+TypeId_1")]
    class UniversalCameraHistory_TypeId_1<T>: __il::Il2CppObject {}
}
