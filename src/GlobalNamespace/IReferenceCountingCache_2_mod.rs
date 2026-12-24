use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IReferenceCountingCache_2")]
cordl_type! {
    #[il2cpp("", "IReferenceCountingCache`2", feature = "IReferenceCountingCache_2")]
    interface IReferenceCountingCache_2<TKey, TValue>, contract = IReferenceCountingCache_2_Methods {
        methods {
            virtual(1) fn AddReference(key: TKey) -> i32;
            virtual(3) fn GetReferenceCount(key: TKey) -> i32;
            virtual(0) fn Insert(key: TKey, item: TValue) -> i32;
            virtual(2) fn RemoveReference(key: TKey) -> i32;
            virtual(4) fn TryGet(key: TKey, result: __il::ByRefMut<TValue>) -> bool;
        }
    }
}
