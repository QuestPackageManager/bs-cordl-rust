use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+LongList")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "LongList", feature = "System+Runtime+Serialization+LongList")]
    class LongList: __il::Il2CppObject {
        fields {
            pub m_values: __il::Gc<__il::Il2CppArray<i64>>,
            pub m_count: i32,
            pub m_totalItems: i32,
            pub m_currentItem: i32,
        }
        methods {
            inst fn Add(value: i64);
            inst fn EnlargeArray();
            inst fn MoveNext() -> bool;
            ctor fn New_0();
            ctor fn New_i32_1(startingSize: i32);
            inst fn RemoveElement(value: i64) -> bool;
            inst fn StartEnumeration();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(startingSize: i32) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Current() -> i64;
        }
    }
}
