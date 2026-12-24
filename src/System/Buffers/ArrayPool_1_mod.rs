use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Buffers+ArrayPool_1")]
cordl_type! {
    #[il2cpp("System.Buffers", "ArrayPool`1", feature = "System+Buffers+ArrayPool_1")]
    class ArrayPool_1<T>: __il::Il2CppObject, contract = ArrayPool_1_Methods {
        methods {
            ctor fn New();
            abstract(4) fn Rent(minimumLength: i32) -> __il::Gc<__il::Il2CppArray<T>>;
            abstract(5) fn Return(array: __il::Gc<__il::Il2CppArray<T>>, clearArray: bool);
            inst fn _ctor() = ".ctor";
            static fn get_Shared() -> __il::Gc<crate::System::Buffers::ArrayPool_1<T>>;
        }
    }
}
