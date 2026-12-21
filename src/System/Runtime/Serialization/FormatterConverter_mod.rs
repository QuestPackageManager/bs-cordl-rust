use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+FormatterConverter")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "FormatterConverter", feature = "System+Runtime+Serialization+FormatterConverter")]
    class FormatterConverter: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::IFormatterConverter,
        }
        methods {
            inst fn Convert(value: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            static fn ThrowValueNullException();
            inst fn ToBoolean(value: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn ToInt32(value: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn ToInt64(value: __il::Gc<__il::Il2CppObject>) -> i64;
            inst fn ToSingle(value: __il::Gc<__il::Il2CppObject>) -> f32;
            inst fn ToString(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
