use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Assertions+AssertionMessageUtil")]
cordl_type! {
    #[il2cpp("UnityEngine.Assertions", "AssertionMessageUtil", feature = "UnityEngine+Assertions+AssertionMessageUtil")]
    class AssertionMessageUtil: __il::Il2CppObject {
        methods {
            static fn BooleanFailureMessage(expected: bool) -> __il::Gc<__il::Il2CppString>;
            static fn GetEqualityMessage(actual: __il::Gc<__il::Il2CppObject>, expected: __il::Gc<__il::Il2CppObject>, expectEqual: bool) -> __il::Gc<__il::Il2CppString>;
            static fn GetMessage_Il2CppString0(failureMessage: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetMessage";
            static fn GetMessage_Il2CppString1(failureMessage: __il::Gc<__il::Il2CppString>, expected: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetMessage";
            static fn NullFailureMessage(value: __il::Gc<__il::Il2CppObject>, expectNull: bool) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
