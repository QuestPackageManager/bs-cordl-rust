use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+ArrayBuilder_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "ArrayBuilder`1", feature = "System+Collections+Generic+ArrayBuilder_1")]
    struct ArrayBuilder_1<T> {
        fields {
            pub _array: __il::Gc<__il::Il2CppArray<T>>,
            pub _count: i32,
        }
        methods {
            inst fn Add(item: T);
            inst fn EnsureCapacity(minimum: i32);
            inst fn UncheckedAdd(item: T);
            inst fn get_Capacity() -> i32;
            inst fn get_Count() -> i32;
            inst fn get_Item(index: i32) -> T;
        }
    }
}
