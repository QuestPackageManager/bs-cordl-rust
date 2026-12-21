use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+SizedArray")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "SizedArray", feature = "System+Runtime+Serialization+Formatters+Binary+SizedArray")]
    class SizedArray: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub objects: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub negObjects: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            inst fn IncreaseCapacity(index: i32);
            ctor fn New_0();
            ctor fn New_SizedArray2(sizedArray: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SizedArray>);
            ctor fn New_i32_1(length: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SizedArray2(sizedArray: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SizedArray>) = ".ctor";
            inst fn _ctor_i32_1(length: i32) = ".ctor";
            inst fn get_Item(index: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn set_Item(index: i32, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
