use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRResult")]
cordl_type! {
    #[il2cpp("", "OVRResult", feature = "OVRResult")]
    class OVRResult: __il::Il2CppObject {
        methods {
            static fn From_TResult_TStatus1<TResult, TStatus>(result: TResult, status: TStatus) -> crate::GlobalNamespace::OVRResult_2<TResult, TStatus> = "From";
            static fn From_TStatus0<TStatus>(status: TStatus) -> crate::GlobalNamespace::OVRResult_1<TStatus> = "From";
        }
    }
}
