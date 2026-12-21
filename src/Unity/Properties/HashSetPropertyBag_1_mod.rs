use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+HashSetPropertyBag_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "HashSetPropertyBag`1", feature = "Unity+Properties+HashSetPropertyBag_1")]
    class HashSetPropertyBag_1<TElement>: crate::Unity::Properties::SetPropertyBagBase_2<__il::Gc<crate::System::Collections::Generic::HashSet_1<TElement>>, TElement> {
        methods {
            virtual(15) fn Instantiate() -> __il::Gc<crate::System::Collections::Generic::HashSet_1<TElement>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(14) fn get_InstantiationKind() -> crate::Unity::Properties::InstantiationKind;
        }
    }
}
