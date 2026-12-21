use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+EnumerableHelpers")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "EnumerableHelpers", feature = "System+Collections+Generic+EnumerableHelpers")]
    class EnumerableHelpers: __il::Il2CppObject {
        methods {
            static fn ToArray_ByRefMut1<T>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, length: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppArray<T>> = "ToArray";
            static fn ToArray_IEnumerable_1_0<T>(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> __il::Gc<__il::Il2CppArray<T>> = "ToArray";
        }
    }
}
