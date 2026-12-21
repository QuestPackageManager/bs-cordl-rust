use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+LargeArrayBuilder_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "LargeArrayBuilder`1", feature = "System+Collections+Generic+LargeArrayBuilder_1")]
    struct LargeArrayBuilder_1<T> {
        fields {
            pub _maxCapacity: i32,
            pub _first: __il::Gc<__il::Il2CppArray<T>>,
            pub _buffers: crate::System::Collections::Generic::ArrayBuilder_1<__il::Gc<__il::Il2CppArray<T>>>,
            pub _current: __il::Gc<__il::Il2CppArray<T>>,
            pub _index: i32,
            pub _count: i32,
        }
        methods {
            inst fn AddRange(items: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            inst fn AddWithBufferAllocation(item: T, destination: __il::ByRefMut<__il::Gc<__il::Il2CppArray<T>>>, index: __il::ByRefMut<i32>);
            inst fn AllocateBuffer();
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<T>>, arrayIndex: i32, count: i32);
            inst fn GetBuffer(index: i32) -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn ToArray() -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn TryMove(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<T>>>) -> bool;
            inst fn _ctor__cordl_bool0(initialize: bool) = ".ctor";
            inst fn _ctor_i32_1(maxCapacity: i32) = ".ctor";
        }
    }
}
