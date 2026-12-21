use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+CollectionExtensions")]
cordl_type! {
    #[il2cpp("Unity.Collections", "CollectionExtensions", feature = "Unity+Collections+CollectionExtensions")]
    class CollectionExtensions: __il::Il2CppObject {
        methods {
            static fn AddToArray<T>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<T>>>, item: T);
            static fn InsertIntoArray<T>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<T>>>, index: i32, item: T);
            static fn RemoveFromArray<T>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<T>>>, index: i32);
            static fn SerializedView<T>(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, serializeElement: __il::Gc<crate::System::Func_2<T, __il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
