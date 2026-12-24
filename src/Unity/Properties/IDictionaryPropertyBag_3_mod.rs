use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IDictionaryPropertyBag_3")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IDictionaryPropertyBag`3", feature = "Unity+Properties+IDictionaryPropertyBag_3")]
    interface IDictionaryPropertyBag_3<TDictionary, TKey, TValue>, contract = IDictionaryPropertyBag_3_Methods {
        implements {
            crate::Unity::Properties::ICollectionPropertyBagAccept_1<TDictionary>,
            crate::Unity::Properties::ICollectionPropertyBag_2<TDictionary, crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>,
            crate::Unity::Properties::IDictionaryPropertyBagAccept_1<TDictionary>,
            crate::Unity::Properties::IKeyedProperties_2<TDictionary, __il::Gc<__il::Il2CppObject>>,
            crate::Unity::Properties::IPropertyBag,
            crate::Unity::Properties::IPropertyBag_1<TDictionary>,
        }
    }
}
