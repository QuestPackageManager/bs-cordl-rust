use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IListPropertyVisitor")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IListPropertyVisitor", feature = "Unity+Properties+IListPropertyVisitor")]
    interface IListPropertyVisitor, contract = IListPropertyVisitor_Methods {
        methods {
            virtual(0) fn Visit<TContainer, TList, TElement>(property: __il::Gc<crate::Unity::Properties::Property_2<TContainer, TList>>, container: __il::ByRefMut<TContainer>, list: __il::ByRefMut<TList>);
        }
    }
}
