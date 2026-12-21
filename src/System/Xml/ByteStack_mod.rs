use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+ByteStack")]
cordl_type! {
    #[il2cpp("System.Xml", "ByteStack", feature = "System+Xml+ByteStack")]
    class ByteStack: __il::Il2CppObject {
        fields {
            pub stack: __il::Gc<__il::Il2CppArray<u8>>,
            pub growthRate: i32,
            pub top: i32,
            pub _cordl_size: i32,
        }
        methods {
            ctor fn New(growthRate: i32);
            inst fn Pop() -> u8;
            inst fn Push(data: u8);
            inst fn _ctor(growthRate: i32) = ".ctor";
        }
    }
}
