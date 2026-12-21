use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NotBurstCompatible+Extensions")]
cordl_type! {
    #[il2cpp("Unity.Collections.NotBurstCompatible", "Extensions", feature = "Unity+Collections+NotBurstCompatible+Extensions")]
    class Extensions: __il::Il2CppObject {
        methods {
            static fn CopyFromNBC<T>(list: crate::Unity::Collections::NativeList_1<T>, array: __il::Gc<__il::Il2CppArray<T>>);
            static fn ToArrayNBC<T>(list: crate::Unity::Collections::NativeList_1<T>) -> __il::Gc<__il::Il2CppArray<T>>;
            static fn ToArray_NativeHashSet_1_0<T>(set: crate::Unity::Collections::NativeHashSet_1<T>) -> __il::Gc<__il::Il2CppArray<T>> = "ToArray";
            static fn ToArray_NativeParallelHashSet_1_1<T>(set: crate::Unity::Collections::NativeParallelHashSet_1<T>) -> __il::Gc<__il::Il2CppArray<T>> = "ToArray";
        }
    }
}
