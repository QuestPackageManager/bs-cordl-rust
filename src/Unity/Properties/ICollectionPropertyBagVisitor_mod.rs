use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+ICollectionPropertyBagVisitor")]
cordl_type! {
    #[il2cpp("Unity.Properties", "ICollectionPropertyBagVisitor", feature = "Unity+Properties+ICollectionPropertyBagVisitor")]
    interface ICollectionPropertyBagVisitor, contract = ICollectionPropertyBagVisitor_Methods {
        methods {
            virtual(0) fn Visit<TCollection, TElement>(properties: __il::Gc<crate::Unity::Properties::ICollectionPropertyBag_2<TCollection, TElement>>, container: __il::ByRefMut<TCollection>);
        }
    }
}
