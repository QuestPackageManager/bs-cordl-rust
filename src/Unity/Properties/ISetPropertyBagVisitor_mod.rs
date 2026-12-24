use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+ISetPropertyBagVisitor")]
cordl_type! {
    #[il2cpp("Unity.Properties", "ISetPropertyBagVisitor", feature = "Unity+Properties+ISetPropertyBagVisitor")]
    interface ISetPropertyBagVisitor, contract = ISetPropertyBagVisitor_Methods {
        methods {
            virtual(0) fn Visit<TSet, TValue>(properties: __il::Gc<crate::Unity::Properties::ISetPropertyBag_2<TSet, TValue>>, container: __il::ByRefMut<TSet>);
        }
    }
}
