use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BinaryHeap_1")]
cordl_type! {
    #[il2cpp("", "BinaryHeap`1", feature = "BinaryHeap_1")]
    class BinaryHeap_1<T>: __il::Il2CppObject {
        fields {
            pub _data: __il::Gc<__il::Il2CppArray<T>>,
            pub _tail: i32,
        }
        methods {
            inst fn Insert(item: T);
            ctor fn New_0();
            ctor fn New_i32_1(capacity: i32);
            inst fn RemoveMin(output: __il::ByRefMut<T>) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(capacity: i32) = ".ctor";
        }
    }
}
