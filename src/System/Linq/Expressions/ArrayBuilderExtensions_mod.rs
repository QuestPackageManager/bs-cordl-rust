use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+ArrayBuilderExtensions")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "ArrayBuilderExtensions", feature = "System+Linq+Expressions+ArrayBuilderExtensions")]
    class ArrayBuilderExtensions: __il::Il2CppObject {
        methods {
            static fn ToReadOnly<T>(builder: crate::System::Collections::Generic::ArrayBuilder_1<T>) -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<T>>;
        }
    }
}
