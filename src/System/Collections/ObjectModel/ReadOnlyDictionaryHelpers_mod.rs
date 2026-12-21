use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+ObjectModel+ReadOnlyDictionaryHelpers")]
cordl_type! {
    #[il2cpp("System.Collections.ObjectModel", "ReadOnlyDictionaryHelpers", feature = "System+Collections+ObjectModel+ReadOnlyDictionaryHelpers")]
    class ReadOnlyDictionaryHelpers: __il::Il2CppObject {
        methods {
            static fn CopyToNonGenericICollectionHelper<T>(collection: __il::Gc<crate::System::Collections::Generic::ICollection_1<T>>, array: __il::Gc<crate::System::Array>, index: i32);
        }
    }
}
