use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+SparselyPopulatedArrayAddInfo_1")]
cordl_type! {
    #[il2cpp("System.Threading", "SparselyPopulatedArrayAddInfo`1", feature = "System+Threading+SparselyPopulatedArrayAddInfo_1")]
    struct SparselyPopulatedArrayAddInfo_1<T> {
        fields {
            pub _source: __il::Gc<crate::System::Threading::SparselyPopulatedArrayFragment_1<T>>,
            pub _index: i32,
        }
        methods {
            inst fn _ctor(source: __il::Gc<crate::System::Threading::SparselyPopulatedArrayFragment_1<T>>, index: i32) = ".ctor";
            inst fn get_Index() -> i32;
            inst fn get_Source() -> __il::Gc<crate::System::Threading::SparselyPopulatedArrayFragment_1<T>>;
        }
    }
}
