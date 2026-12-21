use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+Utils+CollectionExtensions")]
cordl_type! {
    #[il2cpp("System.Dynamic.Utils", "CollectionExtensions", feature = "System+Dynamic+Utils+CollectionExtensions")]
    class CollectionExtensions: __il::Il2CppObject {
        methods {
            static fn AddFirst<T>(list: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<T>>, item: T) -> __il::Gc<crate::System::Runtime::CompilerServices::TrueReadOnlyCollection_1<T>>;
            static fn AddLast<T>(array: __il::Gc<__il::Il2CppArray<T>>, item: T) -> __il::Gc<__il::Il2CppArray<T>>;
            static fn RemoveFirst<T>(array: __il::Gc<__il::Il2CppArray<T>>) -> __il::Gc<__il::Il2CppArray<T>>;
            static fn RemoveLast<T>(array: __il::Gc<__il::Il2CppArray<T>>) -> __il::Gc<__il::Il2CppArray<T>>;
            static fn ToReadOnly<T>(enumerable: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<T>>;
        }
    }
}
