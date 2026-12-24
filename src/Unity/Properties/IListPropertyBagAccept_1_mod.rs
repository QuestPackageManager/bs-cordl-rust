use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IListPropertyBagAccept_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IListPropertyBagAccept`1", feature = "Unity+Properties+IListPropertyBagAccept_1")]
    interface IListPropertyBagAccept_1<TContainer>, contract = IListPropertyBagAccept_1_Methods {
        methods {
            virtual(0) fn Accept(visitor: __il::Gc<crate::Unity::Properties::IListPropertyBagVisitor>, container: __il::ByRefMut<TContainer>);
        }
    }
}
