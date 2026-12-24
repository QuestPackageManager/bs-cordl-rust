use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+IFormatterConverter")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "IFormatterConverter", feature = "System+Runtime+Serialization+IFormatterConverter")]
    interface IFormatterConverter, contract = IFormatterConverter_Methods {
        methods {
            virtual(0) fn Convert(value: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            virtual(1) fn ToBoolean(value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn ToInt32(value: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(3) fn ToInt64(value: __il::Gc<__il::Il2CppObject>) -> i64;
            virtual(4) fn ToSingle(value: __il::Gc<__il::Il2CppObject>) -> f32;
            virtual(5) fn ToString(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
