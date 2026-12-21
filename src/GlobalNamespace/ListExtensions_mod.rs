use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ListExtensions")]
cordl_type! {
    #[il2cpp("", "ListExtensions", feature = "ListExtensions")]
    class ListExtensions: __il::Il2CppObject {
        methods {
            static fn FindIndex<T>(list: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<T>>, _cordl_match: __il::Gc<crate::System::Predicate_1<T>>) -> i32;
            static fn IndexOf<T>(_cordl_self: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<T>>, item: T) -> i32;
            static fn InsertIntoSortedListFromEnd<T>(sortedList: __il::Gc<crate::System::Collections::Generic::List_1<T>>, newItem: T);
        }
    }
}
