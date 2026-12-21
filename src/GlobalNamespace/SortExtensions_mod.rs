use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SortExtensions")]
cordl_type! {
    #[il2cpp("", "SortExtensions", feature = "SortExtensions")]
    class SortExtensions: __il::Il2CppObject {
        methods {
            static fn InsertSorted<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>, item: T, getSortIndex: __il::Gc<crate::System::Func_2<T, i32>>);
            static fn Sort<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>, getSortIndex: __il::Gc<crate::System::Func_2<T, i32>>);
        }
    }
}
