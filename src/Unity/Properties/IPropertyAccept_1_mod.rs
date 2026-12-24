use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IPropertyAccept_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IPropertyAccept`1", feature = "Unity+Properties+IPropertyAccept_1")]
    interface IPropertyAccept_1<TContainer>, contract = IPropertyAccept_1_Methods {
        methods {
            virtual(0) fn Accept(visitor: __il::Gc<crate::Unity::Properties::IPropertyVisitor>, container: __il::ByRefMut<TContainer>);
        }
    }
}
