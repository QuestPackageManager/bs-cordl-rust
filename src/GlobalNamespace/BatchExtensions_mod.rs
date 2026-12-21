use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BatchExtensions")]
cordl_type! {
    #[il2cpp("", "BatchExtensions", feature = "BatchExtensions")]
    class BatchExtensions: __il::Il2CppObject {
        methods {
            static fn Batch<T>(enumerable: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, batchSize: i32) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Collections::Generic::List_1<T>>>>;
        }
    }
}
