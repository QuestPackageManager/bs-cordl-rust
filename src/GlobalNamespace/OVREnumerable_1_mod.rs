use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVREnumerable_1")]
cordl_type! {
    #[il2cpp("", "OVREnumerable`1", feature = "OVREnumerable_1")]
    struct OVREnumerable_1<T> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _enumerable: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>,
        }
        types {
            #[cfg(feature = "OVREnumerable_1+Enumerator")]
            pub Enumerator = crate::GlobalNamespace::OVREnumerable_1_Enumerator<T>;
        }
        methods {
            inst fn GetCount() -> i32;
            inst fn GetEnumerator() -> crate::GlobalNamespace::OVREnumerable_1_Enumerator<T>;
            inst fn System_Collections_Generic_IEnumerable_T__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>> = "System.Collections.Generic.IEnumerable<T>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn TryGetCount(count: __il::ByRefMut<i32>) -> bool;
            inst fn _ctor(enumerable: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) = ".ctor";
            inst fn get_Count() -> crate::System::Nullable_1<i32>;
        }
    }
}
#[cfg(feature = "cordl_class_OVREnumerable_1+Enumerator")]
cordl_type! {
    #[il2cpp("", "OVREnumerable`1/Enumerator", feature = "OVREnumerable_1+Enumerator")]
    struct OVREnumerable_1_Enumerator<T> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<T>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _listIndex: i32,
            pub _type: crate::GlobalNamespace::OVREnumerable_1_Enumerator_CollectionType<T>,
            pub _listCount: i32,
            pub _enumerator: __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>>,
            pub _readOnlyList: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<T>>,
            pub _setEnumerator: crate::System::Collections::Generic::HashSet_1_Enumerator<T>,
            pub _queueEnumerator: crate::System::Collections::Generic::Queue_1_Enumerator<T>,
            pub _listEnumerator: crate::System::Collections::Generic::List_1_Enumerator<T>,
        }
        types {
            #[cfg(feature = "OVREnumerable_1+Enumerator+CollectionType")]
            pub CollectionType = crate::GlobalNamespace::OVREnumerable_1_Enumerator_CollectionType<T>;
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn MoveNextReadOnlyList() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn ValidateAndThrow();
            inst fn _ctor(enumerable: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) = ".ctor";
            inst fn get_Current() -> T;
        }
    }
}
#[cfg(feature = "cordl_class_OVREnumerable_1+Enumerator+CollectionType")]
cordl_type! {
    #[il2cpp("", "OVREnumerable`1/Enumerator/CollectionType")]
    enum OVREnumerable_1_Enumerator_CollectionType<T>: i32 {
        Enumerable = 5i32,
        List = 2i32,
        None = 0i32,
        Queue = 4i32,
        ReadOnlyList = 1i32,
        Set = 3i32,
    }
}
