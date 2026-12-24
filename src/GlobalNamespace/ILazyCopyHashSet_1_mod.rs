use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ILazyCopyHashSet_1")]
cordl_type! {
    #[il2cpp("", "ILazyCopyHashSet`1", feature = "ILazyCopyHashSet_1")]
    interface ILazyCopyHashSet_1<T>, contract = ILazyCopyHashSet_1_Methods {
        methods {
            virtual(0) fn Add(item: T);
            virtual(1) fn Remove(item: T);
        }
    }
}
