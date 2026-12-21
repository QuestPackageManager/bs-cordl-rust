use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+LowLevelList_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "LowLevelList`1", feature = "System+Collections+Generic+LowLevelList_1")]
    class LowLevelList_1<T>: __il::Il2CppObject {
        fields {
            pub _items: __il::Gc<__il::Il2CppArray<T>>,
            pub _size: i32,
            pub _version: i32,
        }
        methods {
            inst fn Add(item: T);
            inst fn AddRange(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            inst fn Clear();
            inst fn Contains(item: T) -> bool;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<T>>, arrayIndex: i32);
            inst fn EnsureCapacity(min: i32);
            inst fn IndexOf(item: T) -> i32;
            inst fn Insert(index: i32, item: T);
            inst fn InsertRange(index: i32, collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            ctor fn New_0();
            ctor fn New_i32_1(capacity: i32);
            inst fn Remove(item: T) -> bool;
            inst fn RemoveAll(_cordl_match: __il::Gc<crate::System::Predicate_1<T>>) -> i32;
            inst fn RemoveAt(index: i32);
            inst fn ToArray() -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(capacity: i32) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_Count() -> i32;
            inst fn get_Item(index: i32) -> T;
            inst fn set_Capacity(value: i32);
            inst fn set_Item(index: i32, value: T);
        }
    }
}
