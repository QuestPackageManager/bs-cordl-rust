use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+ISetPropertyBag_2")]
cordl_type! {
    #[il2cpp("Unity.Properties", "ISetPropertyBag`2", feature = "Unity+Properties+ISetPropertyBag_2")]
    interface ISetPropertyBag_2<TSet, TElement>, contract = ISetPropertyBag_2_Methods {
        implements {
            crate::Unity::Properties::ICollectionPropertyBagAccept_1<TSet>,
            crate::Unity::Properties::ICollectionPropertyBag_2<TSet, TElement>,
            crate::Unity::Properties::IKeyedProperties_2<TSet, __il::Gc<__il::Il2CppObject>>,
            crate::Unity::Properties::IPropertyBag,
            crate::Unity::Properties::IPropertyBag_1<TSet>,
            crate::Unity::Properties::ISetPropertyBagAccept_1<TSet>,
        }
    }
}
