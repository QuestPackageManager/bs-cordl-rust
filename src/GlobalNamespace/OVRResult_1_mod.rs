use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRResult_1")]
cordl_type! {
    #[il2cpp("", "OVRResult`1", feature = "OVRResult_1")]
    struct OVRResult_1<TStatus> {
        implements {
            crate::System::IEquatable_1<crate::GlobalNamespace::OVRResult_1<TStatus>>,
        }
        fields {
            pub _initialized: bool,
            pub _statusCode: i32,
            pub _status: TStatus,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_OVRResult_1_0(other: crate::GlobalNamespace::OVRResult_1<TStatus>) -> bool = "Equals";
            static fn From(status: TStatus) -> crate::GlobalNamespace::OVRResult_1<TStatus>;
            static fn FromFailure(status: TStatus) -> crate::GlobalNamespace::OVRResult_1<TStatus>;
            static fn FromSuccess(status: TStatus) -> crate::GlobalNamespace::OVRResult_1<TStatus>;
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(status: TStatus) = ".ctor";
            inst fn get_Status() -> TStatus;
            inst fn get_Success() -> bool;
            static fn op_Implicit_OVRPlugin_Result1(result: crate::GlobalNamespace::OVRPlugin_Result) -> crate::GlobalNamespace::OVRResult_1<TStatus> = "op_Implicit";
            static fn op_Implicit_OVRResult_1_0(value: crate::GlobalNamespace::OVRResult_1<TStatus>) -> bool = "op_Implicit";
        }
    }
}
