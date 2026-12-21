use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RollingAverage")]
cordl_type! {
    #[il2cpp("", "RollingAverage", feature = "RollingAverage")]
    class RollingAverage: __il::Il2CppObject {
        fields {
            pub _currentTotal: i64,
            pub _currentAverage: f32,
            pub _buffer: __il::Gc<__il::Il2CppArray<i64>>,
            pub _index: i32,
            pub _length: i32,
        }
        consts {
            kGranularity: i64 = 1000i64;
        }
        methods {
            ctor fn New(window: i32);
            inst fn Reset();
            inst fn Update(value: f32);
            inst fn _ctor(window: i32) = ".ctor";
            inst fn get_currentAverage() -> f32;
            inst fn get_hasValue() -> bool;
        }
    }
}
