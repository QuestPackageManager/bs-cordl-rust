use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IListPropertyBagVisitor")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IListPropertyBagVisitor", feature = "Unity+Properties+IListPropertyBagVisitor")]
    interface IListPropertyBagVisitor, contract = IListPropertyBagVisitor_Methods {
        methods {
            virtual(0) fn Visit<TList, TElement>(properties: __il::Gc<crate::Unity::Properties::IListPropertyBag_2<TList, TElement>>, container: __il::ByRefMut<TList>);
        }
    }
}
