use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+HashHelpers")]
cordl_type! {
    #[il2cpp("System.Collections", "HashHelpers", feature = "System+Collections+HashHelpers")]
    class HashHelpers: __il::Il2CppObject {
        methods {
            static fn ExpandPrime(oldSize: i32) -> i32;
            static fn GetPrime(min: i32) -> i32;
            static fn IsPrime(candidate: i32) -> bool;
            static fn get_SerializationInfoTable() -> __il::Gc<crate::System::Runtime::CompilerServices::ConditionalWeakTable_2<__il::Gc<__il::Il2CppObject>, __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>>>;
        }
    }
}
