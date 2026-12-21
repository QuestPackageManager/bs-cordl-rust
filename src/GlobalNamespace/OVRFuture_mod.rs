use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRFuture")]
cordl_type! {
    #[il2cpp("", "OVRFuture", feature = "OVRFuture")]
    class OVRFuture: __il::Il2CppObject {
        methods {
            static fn When(future: u64, cancellationToken: crate::System::Threading::CancellationToken) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRPlugin_Result>;
            static fn _When_g__CheckCancellationAndThrow_0_1(futureToCancel: u64, token: crate::System::Threading::CancellationToken) = "<When>g__CheckCancellationAndThrow|0_1";
            static fn _When_g__LogIfNotSuccess_0_0(value: crate::GlobalNamespace::OVRPlugin_Result, msg: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::OVRPlugin_Result = "<When>g__LogIfNotSuccess|0_0";
        }
    }
}
