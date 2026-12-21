use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LongRollingAverage")]
cordl_type! {
    #[il2cpp("", "LongRollingAverage", feature = "LongRollingAverage")]
    class LongRollingAverage: __il::Il2CppObject {
        fields {
            pub _currentTotal: i64,
            pub _currentAverage: i64,
            pub _buffer: __il::Gc<__il::Il2CppArray<i64>>,
            pub _index: i32,
            pub _length: i32,
        }
        methods {
            ctor fn New(window: i32);
            inst fn Reset();
            inst fn Update(value: i64);
            inst fn _ctor(window: i32) = ".ctor";
            inst fn get_currentAverage() -> i64;
            inst fn get_hasValue() -> bool;
        }
    }
}
