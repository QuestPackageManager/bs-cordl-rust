use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRResult_2")]
cordl_type! {
    #[il2cpp("", "OVRResult`2", feature = "OVRResult_2")]
    struct OVRResult_2<TValue, TStatus> {
        implements {
            crate::System::IEquatable_1<crate::GlobalNamespace::OVRResult_2<TValue, TStatus>>,
        }
        fields {
            pub _initialized: bool,
            pub _value: TValue,
            pub _statusCode: i32,
            pub _status: TStatus,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_OVRResult_2_0(other: crate::GlobalNamespace::OVRResult_2<TValue, TStatus>) -> bool = "Equals";
            static fn From(value: TValue, status: TStatus) -> crate::GlobalNamespace::OVRResult_2<TValue, TStatus>;
            static fn FromFailure(status: TStatus) -> crate::GlobalNamespace::OVRResult_2<TValue, TStatus>;
            static fn FromSuccess(value: TValue, status: TStatus) -> crate::GlobalNamespace::OVRResult_2<TValue, TStatus>;
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TryGetValue(value: __il::ByRefMut<TValue>) -> bool;
            inst fn _ctor(value: TValue, status: TStatus) = ".ctor";
            inst fn get_HasValue() -> bool;
            inst fn get_Status() -> TStatus;
            inst fn get_Success() -> bool;
            inst fn get_Value() -> TValue;
            static fn op_Implicit_OVRPlugin_Result1(result: crate::GlobalNamespace::OVRPlugin_Result) -> crate::GlobalNamespace::OVRResult_2<TValue, TStatus> = "op_Implicit";
            static fn op_Implicit_OVRResult_2_0(value: crate::GlobalNamespace::OVRResult_2<TValue, TStatus>) -> bool = "op_Implicit";
        }
    }
}
