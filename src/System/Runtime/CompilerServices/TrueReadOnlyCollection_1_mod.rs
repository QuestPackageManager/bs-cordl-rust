use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+TrueReadOnlyCollection_1")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "TrueReadOnlyCollection`1", feature = "System+Runtime+CompilerServices+TrueReadOnlyCollection_1")]
    class TrueReadOnlyCollection_1<T>: crate::System::Collections::ObjectModel::ReadOnlyCollection_1<T> {
        methods {
            ctor fn New(list: __il::Gc<__il::Il2CppArray<T>>);
            inst fn _ctor(list: __il::Gc<__il::Il2CppArray<T>>) = ".ctor";
        }
    }
}
