use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IListPropertyAccept_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IListPropertyAccept`1", feature = "Unity+Properties+IListPropertyAccept_1")]
    interface IListPropertyAccept_1<TList>, contract = IListPropertyAccept_1_Methods {
        methods {
            virtual(0) fn Accept<TContainer>(visitor: __il::Gc<crate::Unity::Properties::IListPropertyVisitor>, property: __il::Gc<crate::Unity::Properties::Property_2<TContainer, TList>>, container: __il::ByRefMut<TContainer>, list: __il::ByRefMut<TList>);
        }
    }
}
