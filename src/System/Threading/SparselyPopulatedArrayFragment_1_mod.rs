use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+SparselyPopulatedArrayFragment_1")]
cordl_type! {
    #[il2cpp("System.Threading", "SparselyPopulatedArrayFragment`1", feature = "System+Threading+SparselyPopulatedArrayFragment_1")]
    class SparselyPopulatedArrayFragment_1<T>: __il::Il2CppObject {
        fields {
            pub _elements: __il::Gc<__il::Il2CppArray<T>>,
            pub _freeCount: i32,
            pub _next: __il::Gc<crate::System::Threading::SparselyPopulatedArrayFragment_1<T>>,
            pub _prev: __il::Gc<crate::System::Threading::SparselyPopulatedArrayFragment_1<T>>,
        }
        methods {
            ctor fn New_SparselyPopulatedArrayFragment_1_1(_cordl_size: i32, prev: __il::Gc<crate::System::Threading::SparselyPopulatedArrayFragment_1<T>>);
            ctor fn New_i32_0(_cordl_size: i32);
            inst fn SafeAtomicRemove(index: i32, expectedElement: T) -> T;
            inst fn _ctor_SparselyPopulatedArrayFragment_1_1(_cordl_size: i32, prev: __il::Gc<crate::System::Threading::SparselyPopulatedArrayFragment_1<T>>) = ".ctor";
            inst fn _ctor_i32_0(_cordl_size: i32) = ".ctor";
            inst fn get_Item(index: i32) -> T;
            inst fn get_Length() -> i32;
            inst fn get_Prev() -> __il::Gc<crate::System::Threading::SparselyPopulatedArrayFragment_1<T>>;
        }
    }
}
