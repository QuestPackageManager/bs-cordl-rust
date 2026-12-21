use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+DictionaryPropertyBag_2")]
cordl_type! {
    #[il2cpp("Unity.Properties", "DictionaryPropertyBag`2", feature = "Unity+Properties+DictionaryPropertyBag_2")]
    class DictionaryPropertyBag_2<TKey, TValue>: crate::Unity::Properties::KeyValueCollectionPropertyBag_3<__il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>, TKey, TValue> {
        methods {
            virtual(15) fn Instantiate() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(14) fn get_InstantiationKind() -> crate::Unity::Properties::InstantiationKind;
        }
    }
}
