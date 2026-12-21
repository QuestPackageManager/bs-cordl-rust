use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMAutoincrementedRequestId")]
cordl_type! {
    #[il2cpp("", "HMAutoincrementedRequestId", feature = "HMAutoincrementedRequestId")]
    class HMAutoincrementedRequestId: __il::Il2CppObject {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::GlobalNamespace::HMAutoincrementedRequestId>>,
        }
        fields {
            pub _requestId: u64,
        }
        methods {
            inst fn Equals_HMAutoincrementedRequestId0(obj: __il::Gc<crate::GlobalNamespace::HMAutoincrementedRequestId>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_RequestId() -> u64;
        }
    }
}
