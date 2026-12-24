use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ICameraHistoryWriteAccess")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ICameraHistoryWriteAccess", feature = "UnityEngine+Rendering+ICameraHistoryWriteAccess")]
    interface ICameraHistoryWriteAccess, contract = ICameraHistoryWriteAccess_Methods {
        methods {
            virtual(1) fn GetHistoryForWrite<Type>() -> Type;
            virtual(0) fn IsAccessRequested<Type>() -> bool;
            virtual(2) fn IsWritten<Type>() -> bool;
        }
    }
}
