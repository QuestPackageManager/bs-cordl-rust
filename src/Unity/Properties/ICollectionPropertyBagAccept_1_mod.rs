use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+ICollectionPropertyBagAccept_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "ICollectionPropertyBagAccept`1", feature = "Unity+Properties+ICollectionPropertyBagAccept_1")]
    interface ICollectionPropertyBagAccept_1<TContainer>, contract = ICollectionPropertyBagAccept_1_Methods {
        methods {
            virtual(0) fn Accept(visitor: __il::Gc<crate::Unity::Properties::ICollectionPropertyBagVisitor>, container: __il::ByRefMut<TContainer>);
        }
    }
}
