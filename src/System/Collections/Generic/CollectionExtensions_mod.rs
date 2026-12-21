use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+CollectionExtensions")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "CollectionExtensions", feature = "System+Collections+Generic+CollectionExtensions")]
    class CollectionExtensions: __il::Il2CppObject {
        methods {
            static fn GetValueOrDefault_IReadOnlyDictionary_2_TKey0<TKey, TValue>(dictionary: __il::Gc<crate::System::Collections::Generic::IReadOnlyDictionary_2<TKey, TValue>>, key: TKey) -> TValue = "GetValueOrDefault";
            static fn GetValueOrDefault_TValue1<TKey, TValue>(dictionary: __il::Gc<crate::System::Collections::Generic::IReadOnlyDictionary_2<TKey, TValue>>, key: TKey, defaultValue: TValue) -> TValue = "GetValueOrDefault";
        }
    }
}
