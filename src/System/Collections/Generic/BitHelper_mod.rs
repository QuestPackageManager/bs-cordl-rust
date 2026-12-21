use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+BitHelper")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "BitHelper", feature = "System+Collections+Generic+BitHelper")]
    class BitHelper: __il::Il2CppObject {
        fields {
            pub _length: i32,
            pub _arrayPtr: __il::Gc<__il::Il2CppObject>,
            pub _array: __il::Gc<__il::Il2CppArray<i32>>,
            pub _useStackAlloc: bool,
        }
        methods {
            inst fn IsMarked(bitPosition: i32) -> bool;
            inst fn MarkBit(bitPosition: i32);
            ctor fn New_Il2CppArray1(bitArray: __il::Gc<__il::Il2CppArray<i32>>, length: i32);
            ctor fn New_Il2CppObject0(bitArrayPtr: __il::Gc<__il::Il2CppObject>, length: i32);
            static fn ToIntArrayLength(n: i32) -> i32;
            inst fn _ctor_Il2CppArray1(bitArray: __il::Gc<__il::Il2CppArray<i32>>, length: i32) = ".ctor";
            inst fn _ctor_Il2CppObject0(bitArrayPtr: __il::Gc<__il::Il2CppObject>, length: i32) = ".ctor";
        }
    }
}
