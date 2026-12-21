use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+ArrayPropertyBag_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "ArrayPropertyBag`1", feature = "Unity+Properties+ArrayPropertyBag_1")]
    class ArrayPropertyBag_1<TElement>: crate::Unity::Properties::IndexedCollectionPropertyBag_2<__il::Gc<__il::Il2CppArray<TElement>>, TElement> {
        methods {
            virtual(15) fn Instantiate() -> __il::Gc<__il::Il2CppArray<TElement>>;
            virtual(25) fn InstantiateWithCount(count: i32) -> __il::Gc<__il::Il2CppArray<TElement>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(14) fn get_InstantiationKind() -> crate::Unity::Properties::InstantiationKind;
        }
    }
}
