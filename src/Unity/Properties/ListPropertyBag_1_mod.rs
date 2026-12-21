use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+ListPropertyBag_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "ListPropertyBag`1", feature = "Unity+Properties+ListPropertyBag_1")]
    class ListPropertyBag_1<TElement>: crate::Unity::Properties::IndexedCollectionPropertyBag_2<__il::Gc<crate::System::Collections::Generic::List_1<TElement>>, TElement> {
        methods {
            virtual(15) fn Instantiate() -> __il::Gc<crate::System::Collections::Generic::List_1<TElement>>;
            virtual(25) fn InstantiateWithCount(count: i32) -> __il::Gc<crate::System::Collections::Generic::List_1<TElement>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(14) fn get_InstantiationKind() -> crate::Unity::Properties::InstantiationKind;
        }
    }
}
