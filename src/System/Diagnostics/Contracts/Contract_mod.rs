use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+Contracts+Contract")]
cordl_type! {
    #[il2cpp("System.Diagnostics.Contracts", "Contract", feature = "System+Diagnostics+Contracts+Contract")]
    class Contract: __il::Il2CppObject {
        methods {
            static fn ForAll<T>(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, predicate: __il::Gc<crate::System::Predicate_1<T>>) -> bool;
        }
    }
}
