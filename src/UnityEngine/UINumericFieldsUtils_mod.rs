use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UINumericFieldsUtils")]
cordl_type! {
    #[il2cpp("UnityEngine", "UINumericFieldsUtils", feature = "UnityEngine+UINumericFieldsUtils")]
    class UINumericFieldsUtils: __il::Il2CppObject {
        methods {
            static fn TryConvertStringToDouble_ByRefMut0(str: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<f64>, expr: __il::ByRefMut<__il::Gc<crate::UnityEngine::ExpressionEvaluator_Expression>>) -> bool = "TryConvertStringToDouble";
            static fn TryConvertStringToDouble_Il2CppString1(str: __il::Gc<__il::Il2CppString>, initialValueAsString: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<f64>) -> bool = "TryConvertStringToDouble";
            static fn TryConvertStringToFloat(str: __il::Gc<__il::Il2CppString>, initialValueAsString: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<f32>) -> bool;
            static fn TryConvertStringToInt(str: __il::Gc<__il::Il2CppString>, initialValueAsString: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<i32>) -> bool;
            static fn TryConvertStringToLong_ByRefMut0(str: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<i64>, expr: __il::ByRefMut<__il::Gc<crate::UnityEngine::ExpressionEvaluator_Expression>>) -> bool = "TryConvertStringToLong";
            static fn TryConvertStringToLong_Il2CppString1(str: __il::Gc<__il::Il2CppString>, initialValueAsString: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<i64>) -> bool = "TryConvertStringToLong";
            static fn TryConvertStringToUInt(str: __il::Gc<__il::Il2CppString>, initialValueAsString: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<u32>) -> bool;
            static fn TryConvertStringToULong_ByRefMut0(str: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<u64>, expr: __il::ByRefMut<__il::Gc<crate::UnityEngine::ExpressionEvaluator_Expression>>) -> bool = "TryConvertStringToULong";
            static fn TryConvertStringToULong_Il2CppString1(str: __il::Gc<__il::Il2CppString>, initialValueAsString: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<u64>) -> bool = "TryConvertStringToULong";
        }
    }
}
