use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AssertExtensions")]
cordl_type! {
    #[il2cpp("", "AssertExtensions", feature = "AssertExtensions")]
    class AssertExtensions: __il::Il2CppObject {
        consts {
            kUnityAssertions: &'static str = "UNITY_ASSERTIONS";
        }
        methods {
            static fn GetMessage<T>(pattern: __il::Gc<__il::Il2CppString>, value: T, other: T, message: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GreaterOrEqual(value: f32, expectedLessValue: f32, message: __il::Gc<__il::Il2CppString>);
            static fn LessThan(value: f32, expectedGreaterValue: f32, message: __il::Gc<__il::Il2CppString>);
        }
    }
}
