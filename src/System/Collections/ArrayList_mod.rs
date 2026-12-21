use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+ArrayList")]
cordl_type! {
    #[il2cpp("System.Collections", "ArrayList", feature = "System+Collections+ArrayList")]
    class ArrayList: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IList,
            crate::System::ICloneable,
        }
        fields {
            pub _items: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub _size: i32,
            pub _version: i32,
            pub _syncRoot: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "System+Collections+ArrayList+ArrayListDebugView")]
            pub ArrayListDebugView = crate::System::Collections::ArrayList_ArrayListDebugView;
            #[cfg(feature = "System+Collections+ArrayList+ArrayListEnumeratorSimple")]
            pub ArrayListEnumeratorSimple = crate::System::Collections::ArrayList_ArrayListEnumeratorSimple;
            #[cfg(feature = "System+Collections+ArrayList+IListWrapper")]
            pub IListWrapper = crate::System::Collections::ArrayList_IListWrapper;
            #[cfg(feature = "System+Collections+ArrayList+ReadOnlyArrayList")]
            pub ReadOnlyArrayList = crate::System::Collections::ArrayList_ReadOnlyArrayList;
        }
        methods {
            static fn Adapter(list: __il::Gc<crate::System::Collections::IList>) -> __il::Gc<crate::System::Collections::ArrayList>;
            virtual(29) fn Add(value: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(30) fn AddRange(c: __il::Gc<crate::System::Collections::ICollection>);
            virtual(31) fn Clear();
            virtual(32) fn Clone() -> __il::Gc<__il::Il2CppObject>;
            virtual(33) fn Contains(item: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(34) fn CopyTo_Array0(array: __il::Gc<crate::System::Array>) = "CopyTo";
            virtual(35) fn CopyTo_Array_i32_1(array: __il::Gc<crate::System::Array>, arrayIndex: i32) = "CopyTo";
            virtual(36) fn CopyTo_i32_Array_i32_i32_2(index: i32, array: __il::Gc<crate::System::Array>, arrayIndex: i32, count: i32) = "CopyTo";
            inst fn EnsureCapacity(min: i32);
            virtual(37) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            virtual(38) fn IndexOf(value: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(39) fn Insert(index: i32, value: __il::Gc<__il::Il2CppObject>);
            virtual(40) fn InsertRange(index: i32, c: __il::Gc<crate::System::Collections::ICollection>);
            ctor fn New_0();
            ctor fn New_ICollection2(c: __il::Gc<crate::System::Collections::ICollection>);
            ctor fn New_i32_1(capacity: i32);
            static fn ReadOnly(list: __il::Gc<crate::System::Collections::ArrayList>) -> __il::Gc<crate::System::Collections::ArrayList>;
            virtual(41) fn Remove(obj: __il::Gc<__il::Il2CppObject>);
            virtual(42) fn RemoveAt(index: i32);
            virtual(43) fn RemoveRange(index: i32, count: i32);
            virtual(44) fn Reverse_0() = "Reverse";
            virtual(45) fn Reverse_i32_i32_1(index: i32, count: i32) = "Reverse";
            virtual(46) fn Sort_IComparer0(comparer: __il::Gc<crate::System::Collections::IComparer>) = "Sort";
            virtual(47) fn Sort_i32_i32_IComparer1(index: i32, count: i32, comparer: __il::Gc<crate::System::Collections::IComparer>) = "Sort";
            virtual(48) fn ToArray_0() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "ToArray";
            virtual(49) fn ToArray_Type1(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Array> = "ToArray";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ICollection2(c: __il::Gc<crate::System::Collections::ICollection>) = ".ctor";
            inst fn _ctor_i32_1(capacity: i32) = ".ctor";
            virtual(22) fn get_Count() -> i32;
            virtual(23) fn get_IsFixedSize() -> bool;
            virtual(24) fn get_IsReadOnly() -> bool;
            virtual(25) fn get_IsSynchronized() -> bool;
            virtual(27) fn get_Item(index: i32) -> __il::Gc<__il::Il2CppObject>;
            virtual(26) fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
            virtual(21) fn set_Capacity(value: i32);
            virtual(28) fn set_Item(index: i32, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+ArrayList+ArrayListDebugView")]
cordl_type! {
    #[il2cpp("System.Collections", "ArrayList/ArrayListDebugView", feature = "System+Collections+ArrayList+ArrayListDebugView")]
    class ArrayList_ArrayListDebugView: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Collections+ArrayList+ArrayListEnumeratorSimple")]
cordl_type! {
    #[il2cpp("System.Collections", "ArrayList/ArrayListEnumeratorSimple", feature = "System+Collections+ArrayList+ArrayListEnumeratorSimple")]
    class ArrayList_ArrayListEnumeratorSimple: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
            crate::System::ICloneable,
        }
        fields {
            pub _list: __il::Gc<crate::System::Collections::ArrayList>,
            pub _index: i32,
            pub _version: i32,
            pub _currentElement: __il::Gc<__il::Il2CppObject>,
            pub _isArrayList: bool,
        }
        methods {
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            inst fn MoveNext() -> bool;
            ctor fn New(list: __il::Gc<crate::System::Collections::ArrayList>);
            inst fn Reset();
            inst fn _ctor(list: __il::Gc<crate::System::Collections::ArrayList>) = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
