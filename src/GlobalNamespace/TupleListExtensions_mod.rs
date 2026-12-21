use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TupleListExtensions")]
cordl_type! {
    #[il2cpp("", "TupleListExtensions", feature = "TupleListExtensions")]
    class TupleListExtensions: __il::Il2CppObject {
        methods {
            static fn Add_IList_1_T1_T2_0<T1, T2>(list: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Tuple_2<T1, T2>>>>, item1: T1, item2: T2) = "Add";
            static fn Add_T3_1<T1, T2, T3>(list: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Tuple_3<T1, T2, T3>>>>, item1: T1, item2: T2, item3: T3) = "Add";
            static fn Add_T3_T4_2<T1, T2, T3, T4>(list: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Tuple_4<T1, T2, T3, T4>>>>, item1: T1, item2: T2, item3: T3, item4: T4) = "Add";
        }
    }
}
