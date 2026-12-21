use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Internal+DefaultValueAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Internal", "DefaultValueAttribute", feature = "UnityEngine+Internal+DefaultValueAttribute")]
    class DefaultValueAttribute: crate::System::Attribute {
        fields {
            pub DefaultValue: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(value: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(value: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
