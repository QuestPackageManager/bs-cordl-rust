use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IDictionaryPropertyBagVisitor")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IDictionaryPropertyBagVisitor", feature = "Unity+Properties+IDictionaryPropertyBagVisitor")]
    interface IDictionaryPropertyBagVisitor {
        methods {
            virtual(0) fn Visit<TDictionary, TKey, TValue>(properties: __il::Gc<crate::Unity::Properties::IDictionaryPropertyBag_3<TDictionary, TKey, TValue>>, container: __il::ByRefMut<TDictionary>);
        }
    }
}
