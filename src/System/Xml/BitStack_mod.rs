use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+BitStack")]
cordl_type! {
    #[il2cpp("System.Xml", "BitStack", feature = "System+Xml+BitStack")]
    class BitStack: __il::Il2CppObject {
        fields {
            pub bitStack: __il::Gc<__il::Il2CppArray<u32>>,
            pub stackPos: i32,
            pub curr: u32,
        }
        methods {
            ctor fn New();
            inst fn PeekBit() -> bool;
            inst fn PopBit() -> bool;
            inst fn PopCurr();
            inst fn PushBit(bit: bool);
            inst fn PushCurr();
            inst fn _ctor() = ".ctor";
        }
    }
}
