use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OperationResultExtensions")]
cordl_type! {
    #[il2cpp("", "OperationResultExtensions", feature = "OperationResultExtensions")]
    class OperationResultExtensions: __il::Il2CppObject {
        methods {
            static fn IsError(res: crate::GlobalNamespace::OVRSpatialAnchor_OperationResult) -> bool;
            static fn IsSuccess(res: crate::GlobalNamespace::OVRSpatialAnchor_OperationResult) -> bool;
            static fn IsWarning(res: crate::GlobalNamespace::OVRSpatialAnchor_OperationResult) -> bool;
        }
    }
}
