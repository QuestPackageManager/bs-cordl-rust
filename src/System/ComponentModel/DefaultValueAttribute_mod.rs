use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+DefaultValueAttribute")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "DefaultValueAttribute", feature = "System+ComponentModel+DefaultValueAttribute")]
    class DefaultValueAttribute: crate::System::Attribute {
        fields {
            pub _value: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_Il2CppObject5(value: __il::Gc<__il::Il2CppObject>);
            ctor fn New_Il2CppString4(value: __il::Gc<__il::Il2CppString>);
            ctor fn New__cordl_bool3(value: bool);
            ctor fn New_f64_2(value: f64);
            ctor fn New_i32_0(value: i32);
            ctor fn New_i64_1(value: i64);
            inst fn _ctor_Il2CppObject5(value: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_Il2CppString4(value: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor__cordl_bool3(value: bool) = ".ctor";
            inst fn _ctor_f64_2(value: f64) = ".ctor";
            inst fn _ctor_i32_0(value: i32) = ".ctor";
            inst fn _ctor_i64_1(value: i64) = ".ctor";
            virtual(7) fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
