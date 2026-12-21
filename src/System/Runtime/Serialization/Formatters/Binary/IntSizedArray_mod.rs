use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+IntSizedArray")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "IntSizedArray", feature = "System+Runtime+Serialization+Formatters+Binary+IntSizedArray")]
    class IntSizedArray: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub objects: __il::Gc<__il::Il2CppArray<i32>>,
            pub negObjects: __il::Gc<__il::Il2CppArray<i32>>,
        }
        methods {
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            inst fn IncreaseCapacity(index: i32);
            ctor fn New_0();
            ctor fn New_IntSizedArray1(sizedArray: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::IntSizedArray>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IntSizedArray1(sizedArray: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::IntSizedArray>) = ".ctor";
            inst fn get_Item(index: i32) -> i32;
            inst fn set_Item(index: i32, value: i32);
        }
    }
}
