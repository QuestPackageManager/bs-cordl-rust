use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+ISetPropertyBagAccept_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "ISetPropertyBagAccept`1", feature = "Unity+Properties+ISetPropertyBagAccept_1")]
    interface ISetPropertyBagAccept_1<TContainer>, contract = ISetPropertyBagAccept_1_Methods {
        methods {
            virtual(0) fn Accept(visitor: __il::Gc<crate::Unity::Properties::ISetPropertyBagVisitor>, container: __il::ByRefMut<TContainer>);
        }
    }
}
