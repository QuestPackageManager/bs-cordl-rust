use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+ICollectionPropertyBag_2")]
cordl_type! {
    #[il2cpp("Unity.Properties", "ICollectionPropertyBag`2", feature = "Unity+Properties+ICollectionPropertyBag_2")]
    interface ICollectionPropertyBag_2<TCollection, TElement>, contract = ICollectionPropertyBag_2_Methods {
        implements {
            crate::Unity::Properties::ICollectionPropertyBagAccept_1<TCollection>,
            crate::Unity::Properties::IPropertyBag,
            crate::Unity::Properties::IPropertyBag_1<TCollection>,
        }
    }
}
