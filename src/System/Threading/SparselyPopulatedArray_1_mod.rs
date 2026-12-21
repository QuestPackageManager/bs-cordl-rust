use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+SparselyPopulatedArray_1")]
cordl_type! {
    #[il2cpp("System.Threading", "SparselyPopulatedArray`1", feature = "System+Threading+SparselyPopulatedArray_1")]
    class SparselyPopulatedArray_1<T>: __il::Il2CppObject {
        fields {
            pub _head: __il::Gc<crate::System::Threading::SparselyPopulatedArrayFragment_1<T>>,
            pub _tail: __il::Gc<crate::System::Threading::SparselyPopulatedArrayFragment_1<T>>,
        }
        methods {
            inst fn Add(element: T) -> crate::System::Threading::SparselyPopulatedArrayAddInfo_1<T>;
            ctor fn New(initialSize: i32);
            inst fn _ctor(initialSize: i32) = ".ctor";
            inst fn get_Tail() -> __il::Gc<crate::System::Threading::SparselyPopulatedArrayFragment_1<T>>;
        }
    }
}
