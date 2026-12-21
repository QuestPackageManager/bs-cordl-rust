use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ModestTree+LinqExtensions")]
cordl_type! {
    #[il2cpp("ModestTree", "LinqExtensions", feature = "ModestTree+LinqExtensions")]
    class LinqExtensions: __il::Il2CppObject {
        methods {
            static fn ContainsItem<T>(list: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, value: T) -> bool;
            static fn Except<T>(list: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, item: T) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>;
            static fn GetDuplicates<T>(list: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>;
            static fn HasAtLeast<T>(enumerable: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, amount: i32) -> bool;
            static fn HasAtMost<T>(enumerable: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, amount: i32) -> bool;
            static fn HasLessThan<T>(enumerable: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, amount: i32) -> bool;
            static fn HasMoreThan<T>(enumerable: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, amount: i32) -> bool;
            static fn IsEmpty_IEnumerable_1_1<T>(enumerable: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool = "IsEmpty";
            static fn IsEmpty_List_1_0<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>) -> bool = "IsEmpty";
            static fn OnlyOrDefault<TSource>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TSource>>) -> TSource;
            static fn Yield<T>(item: T) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>;
        }
    }
}
