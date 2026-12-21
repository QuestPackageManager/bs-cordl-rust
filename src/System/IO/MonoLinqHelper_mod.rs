use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+MonoLinqHelper")]
cordl_type! {
    #[il2cpp("System.IO", "MonoLinqHelper", feature = "System+IO+MonoLinqHelper")]
    class MonoLinqHelper: __il::Il2CppObject {
        methods {
            static fn ToArray<T>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> __il::Gc<__il::Il2CppArray<T>>;
        }
    }
}
