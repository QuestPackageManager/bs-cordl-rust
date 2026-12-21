use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Assertions+Assert")]
cordl_type! {
    #[il2cpp("UnityEngine.Assertions", "Assert", feature = "UnityEngine+Assertions+Assert")]
    class _cordl_Assert: __il::Il2CppObject {
        methods {
            static fn AreEqual_Object_Object_Il2CppString3(expected: __il::Gc<crate::UnityEngine::Object>, actual: __il::Gc<crate::UnityEngine::Object>, message: __il::Gc<__il::Il2CppString>) = "AreEqual";
            static fn AreEqual_T_T0<T>(expected: T, actual: T) = "AreEqual";
            static fn AreEqual_T_T_Il2CppString1<T>(expected: T, actual: T, message: __il::Gc<__il::Il2CppString>) = "AreEqual";
            static fn AreEqual_T_T_Il2CppString_IEqualityComparer_1_2<T>(expected: T, actual: T, message: __il::Gc<__il::Il2CppString>, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<T>>) = "AreEqual";
            static fn AreEqual_i32_i32_4(expected: i32, actual: i32) = "AreEqual";
            static fn AreEqual_i32_i32_Il2CppString5(expected: i32, actual: i32, message: __il::Gc<__il::Il2CppString>) = "AreEqual";
            static fn Fail(message: __il::Gc<__il::Il2CppString>, userMessage: __il::Gc<__il::Il2CppString>);
            static fn IsFalse_Il2CppString1(condition: bool, message: __il::Gc<__il::Il2CppString>) = "IsFalse";
            static fn IsFalse__cordl_bool0(condition: bool) = "IsFalse";
            static fn IsNotNull_Object_Il2CppString2(value: __il::Gc<crate::UnityEngine::Object>, message: __il::Gc<__il::Il2CppString>) = "IsNotNull";
            static fn IsNotNull_T0<T>(value: T) = "IsNotNull";
            static fn IsNotNull_T_Il2CppString1<T>(value: T, message: __il::Gc<__il::Il2CppString>) = "IsNotNull";
            static fn IsNull_Object_Il2CppString2(value: __il::Gc<crate::UnityEngine::Object>, message: __il::Gc<__il::Il2CppString>) = "IsNull";
            static fn IsNull_T0<T>(value: T) = "IsNull";
            static fn IsNull_T_Il2CppString1<T>(value: T, message: __il::Gc<__il::Il2CppString>) = "IsNull";
            static fn IsTrue_Il2CppString1(condition: bool, message: __il::Gc<__il::Il2CppString>) = "IsTrue";
            static fn IsTrue__cordl_bool0(condition: bool) = "IsTrue";
        }
    }
}
