use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+LowLevelListWithIList_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "LowLevelListWithIList`1", feature = "System+Collections+Generic+LowLevelListWithIList_1")]
    class LowLevelListWithIList_1<T>: crate::System::Collections::Generic::LowLevelList_1<T> {
        implements {
            crate::System::Collections::Generic::ICollection_1<T>,
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::Generic::IList_1<T>,
            crate::System::Collections::IEnumerable,
        }
        types {
            #[cfg(feature = "System+Collections+Generic+LowLevelListWithIList_1+Enumerator")]
            pub Enumerator = crate::System::Collections::Generic::LowLevelListWithIList_1_Enumerator<T>;
        }
        methods {
            ctor fn New_0();
            ctor fn New_i32_1(capacity: i32);
            inst fn System_Collections_Generic_ICollection_T__get_IsReadOnly() -> bool = "System.Collections.Generic.ICollection<T>.get_IsReadOnly";
            inst fn System_Collections_Generic_IEnumerable_T__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>> = "System.Collections.Generic.IEnumerable<T>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(capacity: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+LowLevelListWithIList_1+Enumerator")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "LowLevelListWithIList`1/Enumerator", feature = "System+Collections+Generic+LowLevelListWithIList_1+Enumerator")]
    struct LowLevelListWithIList_1_Enumerator<T> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<T>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _list: __il::Gc<crate::System::Collections::Generic::LowLevelListWithIList_1<T>>,
            pub _index: i32,
            pub _version: i32,
            pub _current: T,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn MoveNextRare() -> bool;
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(list: __il::Gc<crate::System::Collections::Generic::LowLevelListWithIList_1<T>>) = ".ctor";
            inst fn get_Current() -> T;
        }
    }
}
