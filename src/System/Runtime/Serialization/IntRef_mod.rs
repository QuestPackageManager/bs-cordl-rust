use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+IntRef")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "IntRef", feature = "System+Runtime+Serialization+IntRef")]
    class IntRef: __il::Il2CppObject {
        fields {
            pub value: i32,
        }
        methods {
            ctor fn New(value: i32);
            inst fn _ctor(value: i32) = ".ctor";
            inst fn get_Value() -> i32;
        }
    }
}
