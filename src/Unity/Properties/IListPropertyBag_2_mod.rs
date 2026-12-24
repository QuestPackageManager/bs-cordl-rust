use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IListPropertyBag_2")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IListPropertyBag`2", feature = "Unity+Properties+IListPropertyBag_2")]
    interface IListPropertyBag_2<TList, TElement>, contract = IListPropertyBag_2_Methods {
        implements {
            crate::Unity::Properties::ICollectionPropertyBagAccept_1<TList>,
            crate::Unity::Properties::ICollectionPropertyBag_2<TList, TElement>,
            crate::Unity::Properties::IIndexedProperties_1<TList>,
            crate::Unity::Properties::IListPropertyAccept_1<TList>,
            crate::Unity::Properties::IListPropertyBagAccept_1<TList>,
            crate::Unity::Properties::IPropertyBag,
            crate::Unity::Properties::IPropertyBag_1<TList>,
        }
    }
}
